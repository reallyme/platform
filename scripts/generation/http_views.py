# SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
# SPDX-License-Identifier: MIT OR Apache-2.0

"""Project the server's restricted HTTP values into generated ProtoJSON types."""

ENUMS = {
    "HealthKind": ("HealthCheckKind", "wire_kind"),
    "HealthStatus": ("HealthStatus", "wire_status"),
    "ReadinessState": ("ReadinessState", "wire_state"),
    "LivenessState": ("LivenessState", "wire_state"),
    "HttpErrorCode": ("ErrorCode", "wire_code"),
}


def _serialize(name, expression):
    return f"""
impl serde::Serialize for {name} {{
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {{
        serde::Serialize::serialize(&{expression}, serializer)
    }}
}}
"""


def enum_view(record, docs):
    wire = record["name"]
    name, method = ENUMS[wire]
    declarations = []
    conversions = []
    for value in record["value"]:
        key = value["name"]
        if value["number"] == 0:
            if not key.endswith("_UNSPECIFIED"):
                raise ValueError("unexpected HTTP enum default")
            continue
        # Worker health has one additional spelling outside the server domain.
        if wire == "HealthStatus" and key == "ok":
            continue
        variant = "".join(token.title() for token in key.split("_"))
        declarations.extend([docs(value, key.replace("_", " ").capitalize() + "."), variant + ","])
        conversions.append(f"Self::{variant} => wire::{wire}::{variant},")
    source = f"""// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.http.v1.{wire}. Do not edit.

{docs(record, name + ".")}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum {name} {{
{chr(10).join(declarations)}
}}

impl {name} {{
    pub(super) const fn {method}(self) -> wire::{wire} {{
        match self {{
            {chr(10).join(conversions)}
        }}
    }}
}}
"""
    if wire == "HttpErrorCode":
        source += """
/// Trait for mapping internal errors through a stable public HTTP error layer.
///
/// Implementations must return only stable, public classifications. They must
/// not expose internal messages, downstream server names, request bodies,
/// credentials, stack traces, or other diagnostic detail through the public
/// response. Rich internal detail belongs in typed errors and safe structured
/// logs, not in transport contracts.
pub trait ToHttpErrorResponse {
    /// Returns the stable public HTTP error classification.
    fn public_http_error(&self) -> PublicHttpError;

    /// Builds the stable public JSON error response.
    fn to_http_error_response(&self) -> JsonErrorResponse {
        self.public_http_error().into_response()
    }
}
"""
    return name, source + _serialize(name, f"self.{method}()")


def _conversion(field):
    key = field["name"]
    kind = field.get("typeName", field["type"])
    if kind == ".google.protobuf.Value":
        # Clients distinguish an explicit null from an absent property.
        return f"self.{key}.map_or_else(Value::null, Value::from).into()"
    if field["type"] == "TYPE_STRING":
        if key == "request_id":
            return "self.request_id.map(|id| id.to_string())"
        return f"Some(self.{key}.to_owned())" if field.get("proto3Optional") else f"self.{key}.to_owned()"
    if field["type"] == "TYPE_ENUM":
        if field.get("proto3Optional"):
            return f"self.{key}.map(|state| state.wire_state().into())"
        return f"self.{key}.wire_{key}().into()"
    if kind == ".reallyme.platform.http.v1.HttpErrorBody":
        return f"self.{key}.wire_message().into()"
    if kind == ".reallyme.platform.http.v1.ErrorDetail" and field["label"] == "LABEL_REPEATED":
        return """self.detail.iter().map(|(name, bytes)| wire::ErrorDetail {
            r#type: name.clone(), value: bytes.clone(), ..Default::default()
        }).collect()"""
    raise ValueError("unsupported HTTP field projection")


def message_codec(name, record):
    wire = record["name"]
    members = [f'{field["name"]}: {_conversion(field)},' for field in record["field"]]
    return f"""

impl {name} {{
    fn wire_message(&self) -> wire::{wire} {{
        wire::{wire} {{
            {chr(10).join(members)}
            ..Default::default()
        }}
    }}
}}
""" + _serialize(name, "self.wire_message()")


def introspection_codec(request, response):
    # RFC 7662 specifies form fields, not ProtoJSON. Pin the exact set of
    # credentials so adding a field cannot silently send it to an issuer.
    keys = ("token", "token_type_hint", "client_id", "client_secret")
    if request["name"] != "TokenIntrospectionRequest" or response["name"] != "TokenIntrospection":
        raise ValueError("unexpected introspection contract")
    pairs = []
    for number, (field, key) in enumerate(zip(request["field"], keys, strict=True), 1):
        if (field["name"] != key or field["number"] != number or field["type"] != "TYPE_STRING"
                or field["label"] != "LABEL_OPTIONAL" or "oneofIndex" in field
                or field.get("jsonName", key) != key):
            raise ValueError("unexpected introspection parameter")
        pairs.append(f'form.append_pair("{key}", request.{key}.as_str());')
    return f"""// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.mcp.v1.TokenIntrospectionRequest. Do not edit.

fn introspection_form(request: TokenIntrospectionRequest) -> Result<Zeroizing<String>, Denial> {{
    // Reserve the entire form before writing secrets so growth cannot release
    // uncleared credentials. Each source byte expands to at most three bytes.
    let mut size = 0usize;
    for (name, value) in [{", ".join(f'("{key}", request.{key}.as_str())' for key in keys)}] {{
        size = value.len().checked_mul(3)
            .and_then(|n| n.checked_add(name.len()))
            .and_then(|n| n.checked_add(2))
            .and_then(|n| n.checked_add(size))
            .filter(|n| *n <= MAXIMUM_FORM_BYTES)
            .ok_or(Denial::Unavailable)?;
    }}
    let mut buffer = String::new();
    buffer.try_reserve_exact(size).map_err(|_| Denial::Unavailable)?;
    let mut form = url::form_urlencoded::Serializer::new(buffer);
    {chr(10).join(pairs)}
    Ok(Zeroizing::new(form.finish()))
}}

fn decode_introspection(body: &[u8]) -> Result<TokenIntrospection, Denial> {{
    if body.len() > MAXIMUM_INTROSPECTION_BYTES {{
        return Err(Denial::Unavailable);
    }}
    serde_json::from_slice(body).map_err(|_| Denial::Unavailable)
}}
"""


def inspection_codec(records):
    package = "reallyme.platform.mcp.v1"
    shapes = {
        "RpcEnvelope": ["string", "Value", "string", "Struct", "Value", "Value"],
        "ToolParameters": ["string", "Struct"],
        "InitializeParameters": ["string"],
    }
    lines = ["""// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/mcp/v1/request_validation.proto. Do not edit.

// Borrow even explicit null tokens. Serde's usual Option decoding treats
// null as absent and would incorrectly accept null IDs as notifications.
fn present_token<'de, D: serde::Deserializer<'de>>(decoder: D)
    -> Result<Option<&'de RawValue>, D::Error> {
    serde::Deserialize::deserialize(decoder).map(Some)
}

fn string_value(value: &RawValue) -> Option<Zeroizing<String>> {
    serde_json::from_str(value.get()).ok().map(Zeroizing::new)
}

#[cfg(feature = "native")]
pub(crate) fn request_id(value: &RawValue) -> Option<rmcp::model::RequestId> {
    serde_json::from_str(value.get()).ok()
}
"""]
    for name, kinds in shapes.items():
        fields = records[package, name]["field"]
        lines.extend(["#[derive(serde::Deserialize)]", f"struct {name}<'a> {{"])
        for field, kind in zip(fields, kinds, strict=True):
            wire_type = "TYPE_STRING" if kind == "string" else "TYPE_MESSAGE"
            if (field["type"] != wire_type or field["label"] != "LABEL_OPTIONAL"
                    or (kind != "string" and field["typeName"] != ".google.protobuf." + kind)):
                raise ValueError("invalid RPC inspection member")
            lines.append(f'#[serde(borrow, default, rename = "{field["jsonName"]}", deserialize_with = "present_token")]')
            lines.append(f'{field["name"]}: Option<&\'a RawValue>,')
        lines.extend(["}", f"impl<'a> {name}<'a> {{", """
    fn read(json: &'a [u8]) -> Result<Self, InspectionError> {
        serde_json::from_slice(json).map_err(|_| InspectionError::InvalidEnvelope)
    }
}"""])
    return "\n".join(lines)
