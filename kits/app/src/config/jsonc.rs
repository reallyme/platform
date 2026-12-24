// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use serde::de::DeserializeOwned;
use thiserror::Error;
use zeroize::Zeroizing;

mod unique_keys;
use unique_keys::validate_unique_object_keys;

include!("../generated/native/sdk_config_jsonc.rs");

impl AppConfigParseError {
    /// Constructs a parse error.
    pub const fn new(reason: AppConfigParseErrorReason) -> Self {
        Self { reason }
    }
}

/// Maximum accepted JSONC input size in bytes.
const MAX_APP_JSONC_BYTES: usize = 1_048_576;

/// Removes JSONC comments from caller-supplied text.
pub fn strip_jsonc_comments(value: &str) -> Result<String, AppConfigParseError> {
    if value.len() > MAX_APP_JSONC_BYTES {
        return Err(AppConfigParseError::new(AppConfigParseErrorReason::TooLong));
    }
    // CR-only comments changed how existing documents parse. Require CRLF so
    // an ambiguous line ending cannot expose a previously commented key.
    if value
        .as_bytes()
        .windows(2)
        .any(|pair| pair[0] == b'\r' && pair[1] != b'\n')
        || value.as_bytes().last() == Some(&b'\r')
    {
        return Err(AppConfigParseError::new(
            AppConfigParseErrorReason::InvalidJson,
        ));
    }
    let mut output = Zeroizing::new(String::with_capacity(value.len()));
    let mut chars = value.chars().peekable();
    let mut in_string = false;
    let mut escaped = false;

    while let Some(character) = chars.next() {
        if in_string {
            output.push(character);

            if escaped {
                escaped = false;
            } else if character == '\\' {
                escaped = true;
            } else if character == '"' {
                in_string = false;
            }

            continue;
        }

        match character {
            '"' => {
                in_string = true;
                output.push(character);
            }
            '/' if chars.peek() == Some(&'/') => {
                let _ = chars.next();
                for next in chars.by_ref() {
                    if matches!(next, '\n' | '\r') {
                        output.push(next);
                        break;
                    }
                }
            }
            '/' if chars.peek() == Some(&'*') => {
                // Comments are whitespace, not token concatenation: 1/*x*/2
                // must remain invalid rather than silently becoming 12.
                output.push(' ');
                let _ = chars.next();
                let mut closed = false;
                let mut previous = '\0';
                for next in chars.by_ref() {
                    if matches!(next, '\n' | '\r') {
                        output.push(next);
                    }

                    if previous == '*' && next == '/' {
                        closed = true;
                        break;
                    }

                    previous = next;
                }

                if !closed {
                    return Err(AppConfigParseError::new(
                        AppConfigParseErrorReason::UnclosedComment,
                    ));
                }
            }
            _ => output.push(character),
        }
    }

    Ok(std::mem::take(&mut *output))
}

#[cfg(test)]
#[path = "jsonc_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "jsonc_boundary_tests.rs"]
mod boundary_tests;
