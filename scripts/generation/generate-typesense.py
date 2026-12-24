# SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
# SPDX-License-Identifier: MIT OR Apache-2.0

"""Compile the Typesense descriptor into its borrowed and validated Rust API."""

import re
import subprocess
import sys

from buf_descriptors import read_descriptor_set
from pathlib import Path

HEADER = """// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/typesense/v1/typesense.proto. Do not edit.
"""
PACKAGE = "reallyme.platform.typesense.v1"
GROUPS = {
    "search": ("SearchRequest", "MultiSearchRequestItem", "MultiSearchRequest",
               "MultiSearchResponse", "MultiSearchResult", "MultiSearchHit",
               "SearchResults", "SearchResultHit"),
    "collection": ("CollectionSchema", "CollectionField"),
    "client": ("HealthResponse", "AliasRequest", "CollectionSchemaRequest",
               "CollectionSchemaUpdateRequest"),
    "import": ("RawImportLine", "ImportBatch", "ImportLine", "ImportResult"),
}
BORROWED = {"SearchRequest", "MultiSearchRequestItem", "MultiSearchRequest",
            "AliasRequest", "CollectionSchemaRequest", "CollectionSchemaUpdateRequest"}
GENERIC = {"SearchResults", "SearchResultHit"}
SCALARS = {"TYPE_STRING": "String", "TYPE_UINT32": "u32", "TYPE_UINT64": "u64",
           "TYPE_FLOAT": "f32", "TYPE_BOOL": "bool"}


def require(condition):
    if not condition:
        raise ValueError("unsupported Typesense contract")


def project_field(group, owner, field):
    name = field["name"]
    kind = field["type"]
    optional = field.get("proto3Optional", False)
    repeated = field["label"] == "LABEL_REPEATED"
    require(re.fullmatch(r"[a-z][a-z0-9_]*", name) and
            ("oneofIndex" not in field or optional))
    require(field["label"] in ("LABEL_OPTIONAL", "LABEL_REPEATED"))
    require(not (optional and repeated))
    if owner == "RawImportLine" and name == "error":
        require(kind == "TYPE_STRING" and optional)
    elif name in ("document", "error"):
        require(kind == "TYPE_MESSAGE" and not repeated and not optional and
                field.get("typeName") == ".google.protobuf.Value")
    if name in ("q", "filter_by", "document", "error"):
        require(field.get("options", {}).get("debugRedact"))
    attributes = []
    public = group == "collection" or (group == "search" and owner not in BORROWED)
    if owner == "ImportBatch":
        require(name == "documents" and repeated and field["typeName"] == ".google.protobuf.Value"
                and field.get("options", {}).get("debugRedact"))
        return "documents: Vec<T>,"
    if owner in ("ImportLine", "ImportResult"):
        require(field.get("options", {}).get("debugRedact"))
        if kind in SCALARS:
            ty = {"TYPE_UINT32": "u16", "TYPE_STRING": "DocumentId", "TYPE_BOOL": "bool"}[kind]
        else:
            require(field["typeName"] in ("." + PACKAGE + ".ImportLine", "." + PACKAGE + ".ImportFailureReason"))
            ty = field["typeName"].split(".")[-1]
        if repeated:
            ty = "Vec<" + ty + ">"
        if optional:
            ty = "Option<" + ty + ">"
        return "pub " + name + ": " + ty + ","
    if kind in SCALARS:
        ty = SCALARS[kind]
        if ty == "String":
            ty = {"collection": "&'a str", "filter_by": "Cow<'a, str>"}.get(
                name, "&'a str" if owner in BORROWED else "String")
            if name in ("name", "alias", "default_sorting_field"):
                ty = {"name": "SearchFieldName" if owner == "CollectionField" else "CollectionName",
                      "alias": "CollectionName", "default_sorting_field": "SortField"}[name]
                if owner in BORROWED:
                    ty = "&'a " + ty
        if name in ("per_page", "num_typos", "code"):
            require(kind == "TYPE_UINT32")
            ty = "u16" if name == "code" else "u8"
    elif field["typeName"] == ".google.protobuf.Value":
        if name == "error":
            return '#[serde(rename="error",default,deserialize_with="error_field_was_present")] error_present: bool,'
        require(name == "document")
        ty = {"SearchResultHit": "T", "RawImportLine": "Option<serde_json::Value>",
              "MultiSearchHit": "serde_json::Value"}[owner]
    elif field["typeName"] == ".google.protobuf.ListValue":
        require(name == "facet_counts")
        ty = "Option<Vec<serde_json::Value>>"
    else:
        require(field["typeName"].startswith("." + PACKAGE + "."))
        ty = field["typeName"].split(".")[-1]
        if ty in BORROWED:
            ty += "<'a>"
        elif ty in GENERIC:
            ty += "<T>"
    if repeated:
        ty = "&'a [crate::typesense::CollectionField]" if group == "client" else "Vec<" + ty + ">"
    if optional:
        ty = "Option<" + ty + ">"
        if owner in BORROWED or group == "collection":
            attributes.append('skip_serializing_if="Option::is_none"')
    if name == "kind":
        require(field["jsonName"] == "type")
        attributes.append('rename="type"')
    if name == "alias":
        attributes.append("skip_serializing")
    if group == "collection" and name == "default_sorting_field":
        attributes.append('deserialize_with="deserialize_default_sorting_field"')
    if name == "use_cache":
        attributes.append('skip_serializing_if="std::ops::Not::not"')
    if name == "sort":
        attributes.append('skip_serializing_if="is_false"')
    if (group == "collection" and (optional or kind == "TYPE_BOOL")) or (
            group == "search" and owner not in BORROWED and name != "document"):
        attributes.append("default")
    prefix = "#[serde(" + ",".join(attributes) + ")]" if attributes else ""
    return prefix + ("pub " if public else "") + name + ": " + ty + ","


def render(group, name, definitions):
    params = "<'a>" if name in BORROWED else "<T>" if name in GENERIC else ""
    derives = "serde::Serialize" if name in BORROWED else "serde::Deserialize"
    if group == "collection":
        derives = "Debug,Clone,PartialEq,Eq,serde::Serialize,serde::Deserialize"
    public = "pub " if group in ("collection", "search") else ""
    if group == "import" and name != "RawImportLine":
        public = "pub "
        derives = "Debug,Clone,PartialEq,Eq" if name != "ImportBatch" else ""
        params = "<T>" if name == "ImportBatch" else ""
    fields = []
    for field in definitions[name]["field"]:
        # Typesense flattens a search into each multi-search item.
        if name == "MultiSearchRequestItem" and field["name"] == "parameters":
            require(field["typeName"] == "." + PACKAGE + ".SearchRequest" and
                    field["label"] == "LABEL_OPTIONAL" and not field.get("proto3Optional") and
                    field.get("options", {}).get("debugRedact"))
            require(definitions["SearchRequest"]["field"])
            fields.extend(definitions["SearchRequest"]["field"])
        else:
            fields.append(field)
    require(fields and len({f["name"] for f in fields}) == len(fields))
    body = "\n".join(field.get("docs", "") + project_field(group, name, field) for field in fields)
    # A missing hits list defaults to empty. Individual documents need no default.
    bound = """#[serde(bound(deserialize = "T: serde::Deserialize<'de>"))]\n""" if name in GENERIC else ""
    derive = f"#[derive({derives})]\n" if derives else ""
    return definitions[name].get("docs", "") + f"{derive}{bound}{public}struct {name}{params} {{\n{body}\n}}\n"


def response_codecs(definitions):
    # Both defaulting rules are specific to the provider's wire format.
    # A null error still means failure. An empty default sort field means absent.
    fields = {(owner, field["name"]) for owner, item in definitions.items() for field in item["field"]}
    require({("CollectionSchema", "default_sorting_field"), ("MultiSearchResult", "error"),
             ("RawImportLine", "success"), ("ImportBatch", "documents")} <= fields)
    return {
        "document_codec": """
impl DocumentBuffer {
    pub(super) fn append<T: serde::Serialize + ?Sized>(&mut self, document: &T) -> TypesenseResult<()> {
        serde_json::to_writer(self, document).map_err(|_| serialization_failed())
    }
}

pub(super) fn encode<T: serde::Serialize + ?Sized>(document: &T) -> TypesenseResult<Bytes> {
    let mut writer = DocumentBuffer::default();
    writer.append(document)?;
    Ok(writer.finish())
}

""",
        "response_codec": """
pub(super) async fn decode_json<T: serde::de::DeserializeOwned>(response: Response) -> TypesenseResult<T> {
    let body = read_body(response).await?;
    serde_json::from_slice(&body).map_err(|_| invalid_body())
}
""",
        "collection": """fn deserialize_default_sorting_field<'de, D>(deserializer: D) -> Result<Option<SortField>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = <Option<String> as serde::Deserialize>::deserialize(deserializer)?;
    match value {
        None => Ok(None),
        Some(value) if value.is_empty() => Ok(None),
        Some(value) => SortField::parse(value)
            .map(Some)
            .map_err(|_| serde::de::Error::custom("invalid default sorting field")),
    }
}
""",
        "search": """fn error_field_was_present<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let _ = <serde::de::IgnoredAny as serde::Deserialize>::deserialize(deserializer)?;
    Ok(true)
}
""",
        "import": """
impl RawImportLine {
    fn decode(line: &str) -> TypesenseResult<Self> {
        serde_json::from_str(line).map_err(|_| TypesenseError::Transport {
            reason: TypesenseTransportReason::InvalidResponseBody,
        })
    }
}

impl<T: SearchDocument> ImportBatch<T> {
    pub(super) fn encode_lines(&self) -> TypesenseResult<bytes::Bytes> {
        let mut writer = super::request_body::DocumentBuffer::default();
        for document in self.documents() {
            writer.append(document)?;
            writer.finish_line()?;
        }
        Ok(writer.finish())
    }
}
""",
    }


def main():
    file, = read_descriptor_set(sys.stdin.buffer)["file"]
    require(file["package"] == PACKAGE)
    comments = {tuple(location.get("path", [])): location.get("leadingComments", "")
                for location in file["sourceCodeInfo"]["location"]}

    def docs(*path):
        return "".join("///" + line.rstrip() + "\n" for line in comments.get(path, "").splitlines())

    for i, message in enumerate(file["messageType"]):
        message["docs"] = docs(4, i)
        for j, field in enumerate(message["field"]):
            field["docs"] = docs(4, i, 2, j)
    definitions = {m["name"]: m for m in file["messageType"]}
    require(set(definitions) == {n for names in GROUPS.values() for n in names})
    outputs = {group: "\n".join(render(group, n, definitions) for n in names)
               for group, names in GROUPS.items()}
    for group, codec in response_codecs(definitions).items():
        outputs[group] = outputs.get(group, "") + codec
    enum, *native = file["enumType"]
    require([item["name"] for item in native] == ["ImportAction", "ImportFailureReason"])
    for index, item in enumerate(native, start=1):
        name = item["name"]
        prefix = re.sub(r"([a-z])([A-Z])", r"\1_\2", name).upper() + "_"
        require(item["value"][0]["name"] == prefix + "UNSPECIFIED")
        members = []
        for j, member in enumerate(item["value"][1:], start=1):
            require(member["name"].startswith(prefix))
            variant = "".join(word.title() for word in member["name"][len(prefix):].split("_"))
            members.append(docs(5, index, 2, j) + variant + ",")
        outputs["import"] += (docs(5, index) + "#[derive(Debug,Clone,Copy,PartialEq,Eq)]\n"
                              + "pub enum " + name + " {\n" + "\n".join(members) + "\n}\n")
    require(enum["name"] == "FieldKind" and enum["value"][0]["name"] == "FIELD_KIND_UNSPECIFIED")
    variants = []
    for i, member in enumerate(enum["value"][1:], start=1):
        label = member["name"].removeprefix("FIELD_KIND_")
        wire = label.lower().replace("_array", "[]")
        variant = "".join(part.title() for part in label.split("_"))
        variants.append(docs(5, 0, 2, i) + f'#[serde(rename="{wire}")] {variant},')
    outputs["schema"] = docs(5, 0) + "#[derive(Debug,Clone,Copy,PartialEq,Eq,serde::Serialize,serde::Deserialize)]\npub enum FieldKind {\n" + "\n".join(variants) + "\n}\n"
    root = Path(__file__).resolve().parents[2] / "kits/typesense/src/generated"
    root.mkdir(parents=True, exist_ok=True)
    for name, source in outputs.items():
        formatted = subprocess.run(["rustfmt", "--edition", "2024", "--emit", "stdout"],
                                   input=HEADER + source, text=True, stdout=subprocess.PIPE, check=True)
        (root / (name + ".rs")).write_text(formatted.stdout)


if __name__ == "__main__":
    main()
