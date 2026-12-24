// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::future::Future;
use std::pin::Pin;

use super::{AppLifecycleError, AppLifecycleName};

include!("../generated/native/sdk_lifecycle_cleanup.rs");
