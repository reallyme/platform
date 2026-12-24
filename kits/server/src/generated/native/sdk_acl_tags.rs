// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_acl_tags.proto. Do not edit.

/// Validated, normalized Tailscale ACL tag.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct AclTag(String);

/// Typed ACL tag validation error.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("ACL tag validation failed")]
pub struct AclTagError {
    reason: AclTagErrorReason,
}

/// Validated ACL tag set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AclTagSet {
    tags: BTreeSet<AclTag>,
}

/// Low-cardinality ACL tag validation reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AclTagErrorReason {
    /// A tag token was empty, too long, or contained unsupported characters.
    InvalidTag,
    /// The tag set exceeded the configured bound.
    TooManyTags,
}

const _: fn(&str) -> Result<AclTag, AclTagError> = AclTag::parse;

const _: fn(&AclTag) -> &str = AclTag::as_str;

const _: fn(&AclTagSet, &AclTagSet) -> bool = AclTagSet::contains_required;

const _: fn(&AclTagSet) -> &BTreeSet<AclTag> = AclTagSet::tags;

const _: fn(AclTagError) -> AclTagErrorReason = AclTagError::reason;
