// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_config_jsonc.proto. Do not edit.

/// JSONC app config parse error.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
#[error("app JSONC config failed parsing")]
pub struct AppConfigParseError {
    reason: AppConfigParseErrorReason,
}

/// Parses a host-provided JSONC app config string into a typed config document.
///
/// This helper never reads files and never includes raw config text in errors.
/// Hosts are responsible for obtaining the string from a file, env/secret
/// manager, or platform config object.
pub fn parse_jsonc_config<T>(value: &str) -> Result<T, AppConfigParseError>
where
    T: DeserializeOwned,
{
    let stripped = Zeroizing::new(strip_jsonc_comments(value)?);
    validate_unique_object_keys(stripped.as_str())
        .map_err(|_| AppConfigParseError::new(AppConfigParseErrorReason::InvalidJson))?;
    serde_json::from_str(stripped.as_str())
        .map_err(|_| AppConfigParseError::new(AppConfigParseErrorReason::InvalidJson))
}

/// Low-cardinality JSONC parse failure reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppConfigParseErrorReason {
    /// A block comment was opened but never closed.
    UnclosedComment,
    /// The JSONC input exceeded the parse size limit.
    TooLong,
    /// The comment-stripped input was not valid JSON for the target type.
    InvalidJson,
}

const _: fn(AppConfigParseErrorReason) -> AppConfigParseError = AppConfigParseError::new;

impl AppConfigParseError {
    /// Returns the typed parse failure reason.
    pub const fn reason(self) -> AppConfigParseErrorReason {
        self.reason
    }
}

const _: fn(&str) -> Result<String, AppConfigParseError> = self::strip_jsonc_comments;
