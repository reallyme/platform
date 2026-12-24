// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::future::Future;
use std::pin::Pin;

use super::AppHealthContribution;
use crate::lifecycle::AppLifecycleError;

include!("../generated/native/sdk_health_contributor.rs");
