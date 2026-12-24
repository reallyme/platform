// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::sync::Arc;

use super::GrpcServerSpec;
use crate::runtime::{RateLimitReader, RateLimitRegistry};

include!("../../generated/native/sdk_runtime_grpc_rate_limit.rs");

impl GrpcServerSpec {
    /// Returns a read-only handle to the listener's eventual admission state.
    /// The handle becomes ready when the runtime initializes the listener.
    pub fn rate_limit_reader(&mut self) -> RateLimitReader {
        self.rate_limit_reader
            .get_or_insert_with(RateLimitReader::unbound)
            .clone()
    }

    pub(crate) fn build_rate_limit_registry(&self) -> Arc<RateLimitRegistry> {
        let policies = self.rate_limit_policies();
        match &self.rate_limit_reader {
            Some(reader) => reader.bind(policies),
            None => Arc::new(RateLimitRegistry::new(policies)),
        }
    }
}
