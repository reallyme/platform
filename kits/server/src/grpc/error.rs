// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use thiserror::Error;

use crate::config::ServiceEnvironment;

include!("../generated/native/sdk_grpc_error.rs");

pub use super::deadline_wire::GrpcDeadlineErrorReason;
