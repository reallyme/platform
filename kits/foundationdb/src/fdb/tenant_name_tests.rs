// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::{
    FoundationDbTenantName, FoundationDbTenantNameError, FoundationDbTenantNameErrorReason,
    MAX_FOUNDATIONDB_TENANT_NAME_LENGTH,
};
use crate::TenantErrorReason;

#[test]
fn tenant_diagnostics_preserve_classification_without_identifiers() {
    let tenant = FoundationDbTenantName::new("private-operations").expect("valid fixture");
    for reason in [
        TenantErrorReason::NotProvisioned { tenant },
        TenantErrorReason::LookupFailed { tenant },
        TenantErrorReason::OpenFailed { tenant },
        TenantErrorReason::AlreadyExists { tenant },
        TenantErrorReason::AdministrationFailed { tenant },
        TenantErrorReason::RepairRequiresEmptyTenant { tenant },
        TenantErrorReason::MetadataMissing {
            tenant,
            field: crate::TenantMetadataField::SchemaVersion,
        },
        TenantErrorReason::MetadataMalformed {
            tenant,
            field: crate::TenantMetadataField::CreatedAt,
        },
        TenantErrorReason::SchemaVersionUnsupported {
            tenant,
            schema_version: 99,
        },
    ] {
        assert!(!reason.to_string().contains("private-operations"));
        assert!(!format!("{reason:?}").contains("private-operations"));
    }
    assert_eq!(
        TenantErrorReason::LookupFailed { tenant }.to_string(),
        "tenant lookup failed"
    );
}

#[test]
fn accepts_stable_operational_name() {
    let name =
        FoundationDbTenantName::new("search-crawl-v1").expect("valid operational tenant name");
    assert_eq!(name.as_bytes(), b"search-crawl-v1");
    assert_eq!(name.to_string(), "search-crawl-v1");
}

#[test]
fn rejects_invalid_candidates() {
    let cases = [
        ("", FoundationDbTenantNameErrorReason::Empty),
        (
            "-tenant",
            FoundationDbTenantNameErrorReason::InvalidBoundary,
        ),
        (
            "tenant-",
            FoundationDbTenantNameErrorReason::InvalidBoundary,
        ),
        (
            "Tenant",
            FoundationDbTenantNameErrorReason::InvalidCharacter,
        ),
        (
            "tenant_name",
            FoundationDbTenantNameErrorReason::InvalidCharacter,
        ),
    ];

    for (candidate, expected_reason) in cases {
        assert_eq!(
            FoundationDbTenantName::new(candidate),
            Err(FoundationDbTenantNameError::Invalid {
                reason: expected_reason,
            })
        );
    }
}

#[test]
fn rejects_oversized_candidate() {
    let candidate = "a".repeat(MAX_FOUNDATIONDB_TENANT_NAME_LENGTH + 1);
    assert_eq!(
        FoundationDbTenantName::new(candidate.as_str()),
        Err(FoundationDbTenantNameError::Invalid {
            reason: FoundationDbTenantNameErrorReason::TooLong,
        })
    );
}
