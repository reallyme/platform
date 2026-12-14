// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Shared response lifetime accounting for native transports.

mod body;
mod budget;
pub(crate) use body::{GuardedBody, StreamEnd};
pub(crate) use budget::{StreamBudget, StreamLease, StreamShutdown};
