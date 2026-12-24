// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/typesense/v1/typesense.proto. Do not edit.
/// Typesense collection schema.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CollectionSchema {
    /// Collection name.
    pub name: CollectionName,
    /// Field definitions.
    pub fields: Vec<CollectionField>,
    /// Optional default sorting field.
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_default_sorting_field",
        default
    )]
    pub default_sorting_field: Option<SortField>,
    /// Optional logical alias name that should point to this physical collection.
    #[serde(skip_serializing_if = "Option::is_none", skip_serializing, default)]
    pub alias: Option<CollectionName>,
}

/// Typesense collection field definition.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CollectionField {
    /// Field name.
    pub name: SearchFieldName,
    /// Field type.
    #[serde(rename = "type")]
    pub kind: FieldKind,
    /// Whether the field is optional.
    #[serde(default)]
    pub optional: bool,
    /// Whether the field is indexed for faceting.
    #[serde(default)]
    pub facet: bool,
    /// Whether the field may be used in sorting. Omit false because geopoints require the implicit sort index.
    #[serde(skip_serializing_if = "is_false", default)]
    pub sort: bool,
    /// Fixed vector dimension count required by Typesense for float arrays.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub num_dim: Option<u32>,
}
fn deserialize_default_sorting_field<'de, D>(deserializer: D) -> Result<Option<SortField>, D::Error>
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
