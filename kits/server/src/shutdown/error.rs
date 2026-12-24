// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use thiserror::Error;

use crate::startup::TaskName;
use crate::task::{ShutdownTimeout, TaskExecutionErrorKind, TaskSetCapacity};

include!("../generated/native/sdk_shutdown_error.rs");
