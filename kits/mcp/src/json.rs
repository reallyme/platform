// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::cell::Cell;
use std::collections::BTreeSet;
use std::fmt;

use serde::Deserializer;
use serde::de::{DeserializeSeed, Error, MapAccess, SeqAccess, Visitor};
use serde_json::value::RawValue;
use zeroize::{Zeroize, Zeroizing};

use crate::inspect::McpRequestProfile;

const MAX_CONTAINER_DEPTH: u8 = 32;
const MAX_SAFE_INTEGER: i64 = 9_007_199_254_740_991;

#[derive(Clone, Copy)]
pub(crate) enum InspectionError {
    MalformedJson,
    InvalidEnvelope,
    TooLarge,
    ProtocolVersion,
}

pub(crate) enum Inspection<'a> {
    Request(&'a RawValue),
    OneWay,
    InvalidToolArguments(ToolCallIdentity<'a>),
}

// Retain only the standard RPC identity needed to correlate a tool failure.
// Invalid arguments never leave the inspector through this path.
pub(crate) struct ToolCallIdentity<'a> {
    #[cfg_attr(not(feature = "native"), allow(dead_code))]
    id: &'a RawValue,
    #[cfg_attr(not(feature = "native"), allow(dead_code))]
    name: &'a RawValue,
}

#[cfg(feature = "native")]
impl ToolCallIdentity<'_> {
    pub(crate) fn request_id(&self) -> Option<rmcp::model::RequestId> {
        request_id(self.id)
    }

    pub(crate) fn tool_name(&self) -> Option<Zeroizing<String>> {
        string_value(self.name)
    }
}

include!("generated/native/inspection_codec.rs");

pub(crate) fn inspect<'a>(
    bytes: &'a [u8],
    max_bytes: u32,
    profile: McpRequestProfile,
    version_header: Option<&str>,
    supported_version: fn(&str) -> bool,
) -> Result<Inspection<'a>, InspectionError> {
    if !u32::try_from(bytes.len()).is_ok_and(|len| len <= max_bytes) {
        return Err(InspectionError::TooLarge);
    }

    let state = Audit::default();
    let mut decoder = serde_json::Deserializer::from_slice(bytes);
    let audit = JsonAudit {
        state: &state,
        depth: 0,
        location: Location::Root,
    };
    if audit
        .deserialize(&mut decoder)
        .and_then(|()| decoder.end())
        .is_err()
    {
        return Err(if state.invalid_structure.get() {
            InspectionError::InvalidEnvelope
        } else {
            InspectionError::MalformedJson
        });
    }
    if bytes
        .iter()
        .copied()
        .find(|byte| !byte.is_ascii_whitespace())
        != Some(b'{')
    {
        return Err(InspectionError::InvalidEnvelope);
    }
    let envelope = RpcEnvelope::read(bytes)?;
    inspect_envelope(
        envelope,
        state.duplicate_argument.get(),
        profile,
        version_header,
        supported_version,
    )
}

fn inspect_envelope<'a>(
    envelope: RpcEnvelope<'a>,
    duplicate_argument: bool,
    profile: McpRequestProfile,
    version_header: Option<&str>,
    supported_version: fn(&str) -> bool,
) -> Result<Inspection<'a>, InspectionError> {
    let id = envelope.id;
    let jsonrpc = envelope.jsonrpc.and_then(string_value);
    if !jsonrpc.is_some_and(|version| *version == "2.0") || id.is_some_and(|id| !valid_id(id)) {
        return Err(InspectionError::InvalidEnvelope);
    }

    let params = envelope.params;
    let result = envelope.result;
    let error = envelope.error;
    let Some(method) = envelope.method else {
        // A stateful transport may accept replies to server-initiated requests.
        let reply = id.is_some() && (result.is_some() ^ error.is_some());
        return if profile == McpRequestProfile::Stateful
            && reply
            && params.is_none()
            && !duplicate_argument
        {
            Ok(Inspection::OneWay)
        } else {
            Err(InspectionError::InvalidEnvelope)
        };
    };
    let method = string_value(method).ok_or(InspectionError::InvalidEnvelope)?;
    if method.is_empty()
        || result.is_some()
        || error.is_some()
        || params.is_some_and(|value| !is_object(value))
    {
        return Err(InspectionError::InvalidEnvelope);
    }

    check_version(&method, params, version_header, supported_version)?;
    if *method == "tools/call" {
        return inspect_tool_call(id, params, duplicate_argument);
    }
    if duplicate_argument {
        return Err(InspectionError::InvalidEnvelope);
    }
    Ok(id.map_or(Inspection::OneWay, Inspection::Request))
}

fn inspect_tool_call<'a>(
    id: Option<&'a RawValue>,
    params: Option<&'a RawValue>,
    duplicate_argument: bool,
) -> Result<Inspection<'a>, InspectionError> {
    let (Some(id), Some(params)) = (id, params) else {
        return Err(InspectionError::InvalidEnvelope);
    };
    let tool = ToolParameters::read(params.get().as_bytes())?;
    let name = tool.name.ok_or(InspectionError::InvalidEnvelope)?;
    if !string_value(name).is_some_and(|name| !name.is_empty()) {
        return Err(InspectionError::InvalidEnvelope);
    }
    if duplicate_argument || tool.arguments.is_some_and(|value| !is_object(value)) {
        return Ok(Inspection::InvalidToolArguments(ToolCallIdentity {
            id,
            name,
        }));
    }
    Ok(Inspection::Request(id))
}

fn check_version(
    method: &str,
    params: Option<&RawValue>,
    header: Option<&str>,
    supported_version: fn(&str) -> bool,
) -> Result<(), InspectionError> {
    let Some(header) = header else { return Ok(()) };
    let valid = if method == "initialize" {
        params
            .and_then(|params| InitializeParameters::read(params.get().as_bytes()).ok())
            .and_then(|params| params.protocol_version)
            .and_then(string_value)
            .is_some_and(|version| *version == header)
    } else {
        supported_version(header)
    };
    if valid {
        Ok(())
    } else {
        Err(InspectionError::ProtocolVersion)
    }
}

fn is_object(value: &RawValue) -> bool {
    value.get().starts_with('{')
}

fn valid_id(id: &RawValue) -> bool {
    id.get().starts_with('"')
        || id
            .get()
            .parse::<i64>()
            .is_ok_and(|id| (-MAX_SAFE_INTEGER..=MAX_SAFE_INTEGER).contains(&id))
}

// The SDKs deserialize to maps that cannot represent duplicate names. This
// visitor checks the original Serde token stream before either SDK sees it.
// A duplicate under tools/call arguments can be mapped to an app-owned failure.
#[derive(Default)]
struct Audit {
    invalid_structure: Cell<bool>,
    duplicate_argument: Cell<bool>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Location {
    Root,
    Params,
    Arguments,
    Elsewhere,
}

impl Location {
    fn member(self, name: &str) -> Self {
        match (self, name) {
            (Self::Root, "params") => Self::Params,
            (Self::Params, "arguments") | (Self::Arguments, _) => Self::Arguments,
            _ => Self::Elsewhere,
        }
    }
}

#[derive(Clone, Copy)]
struct JsonAudit<'a> {
    state: &'a Audit,
    depth: u8,
    location: Location,
}

impl<'de> DeserializeSeed<'de> for JsonAudit<'_> {
    type Value = ();

    fn deserialize<D: Deserializer<'de>>(self, decoder: D) -> Result<(), D::Error> {
        decoder.deserialize_any(self)
    }
}

impl JsonAudit<'_> {
    fn invalid<E: Error>(self) -> E {
        self.state.invalid_structure.set(true);
        E::custom("Invalid MCP JSON structure")
    }

    fn descend<E: Error>(self) -> Result<Self, E> {
        let depth = self.depth.checked_add(1).ok_or_else(|| self.invalid())?;
        if depth > MAX_CONTAINER_DEPTH {
            return Err(self.invalid());
        }
        Ok(Self { depth, ..self })
    }
}

impl<'de> Visitor<'de> for JsonAudit<'_> {
    type Value = ();

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("an MCP JSON value")
    }

    fn visit_unit<E: Error>(self) -> Result<(), E> {
        Ok(())
    }
    fn visit_bool<E: Error>(self, _: bool) -> Result<(), E> {
        Ok(())
    }
    fn visit_i64<E: Error>(self, _: i64) -> Result<(), E> {
        Ok(())
    }
    fn visit_u64<E: Error>(self, _: u64) -> Result<(), E> {
        Ok(())
    }
    fn visit_f64<E: Error>(self, _: f64) -> Result<(), E> {
        Ok(())
    }
    fn visit_str<E: Error>(self, _: &str) -> Result<(), E> {
        Ok(())
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<(), A::Error> {
        let child = self.descend()?;
        let mut names = BTreeSet::new();
        while let Some(key) = map.next_key::<String>()? {
            let key = ObjectKey(key);
            let location = self.location.member(&key.0);
            // This name has special assignment semantics in JavaScript. Reject
            // it at the wire boundary before passing any object to SDK helpers.
            if key.0 == "__proto__" {
                return Err(self.invalid());
            }
            if !names.insert(key) {
                if self.location == Location::Arguments {
                    self.state.duplicate_argument.set(true);
                } else {
                    return Err(self.invalid());
                }
            }
            map.next_value_seed(Self { location, ..child })?;
        }
        Ok(())
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<(), A::Error> {
        let location = if self.location == Location::Arguments {
            Location::Arguments
        } else {
            Location::Elsewhere
        };
        let child = Self {
            location,
            ..self.descend()?
        };
        while seq.next_element_seed(child)?.is_some() {}
        Ok(())
    }
}

#[derive(Ord, PartialOrd, PartialEq, Eq)]
struct ObjectKey(String);

impl Drop for ObjectKey {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}
