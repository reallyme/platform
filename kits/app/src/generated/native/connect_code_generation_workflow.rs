// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.native.v1.ConnectCodeGenerationWorkflow. Do not edit.

/// Required Rust code-generation workflow for Connect-enabled apps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConnectCodeGenerationWorkflow {
    /// `buf generate` before Rust formatting and checks is the production workflow.
    #[default]
    BufGenerateBeforeRustChecks,
}
