// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use thiserror::Error;

use super::tenant_id;
use crate::{FoundationDbConnector, FoundationDbTenantName};

include!("../../generated/native/sdk_fdb_tenant_reservation_types.rs");

impl ReservationGeneration {
    /// Constructs a generation from its durable integer representation.
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the durable integer representation.
    pub const fn value(self) -> u64 {
        self.0
    }
}

impl ReservationId {
    /// Creates an ID before a local intent or takeover is submitted.
    pub fn generate() -> ReservationResult<Self> {
        let mut bytes = [0; 16];
        getrandom::fill(&mut bytes).map_err(|_| ReservationErrorReason::IdentityUnavailable)?;
        Ok(Self(bytes))
    }

    /// Constructs an ID decoded from an operator record.
    pub const fn from_bytes(bytes: [u8; 16]) -> Self {
        Self(bytes)
    }

    /// Returns the fixed-width record representation.
    pub const fn as_bytes(&self) -> &[u8; 16] {
        &self.0
    }
}

impl ReservationControlTenant {
    /// Validates a control tenant identity decoded from a durable record.
    pub fn new(name: FoundationDbTenantName, id: i64) -> ReservationResult<Self> {
        if id < 0 {
            return Err(ReservationErrorReason::InvalidRecord);
        }
        Ok(Self { name, id })
    }

    /// Returns the configured control tenant name.
    pub const fn name(self) -> FoundationDbTenantName {
        self.name
    }

    /// Returns the cluster-assigned ID of the control tenant.
    pub const fn id(self) -> i64 {
        self.id
    }

    /// Loads the control tenant ID from the current cluster.
    pub async fn lookup(
        connector: &FoundationDbConnector,
        name: FoundationDbTenantName,
    ) -> ReservationResult<Self> {
        let id = tenant_id(connector, name)
            .await
            .map_err(|_| ReservationErrorReason::TransactionFailed)?
            .ok_or(ReservationErrorReason::ControlTenantChanged)?;
        Self::new(name, id)
    }
}
