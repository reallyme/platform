// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::str::FromStr;

use super::ShutdownReason;

impl ShutdownMode {
    /// Returns the stable structured-log/config value for this mode.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Graceful => "graceful",
            Self::Fast => "fast",
        }
    }
}

impl FromStr for ShutdownMode {
    type Err = ShutdownModeParseError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "graceful" => Ok(Self::Graceful),
            "fast" => Ok(Self::Fast),
            _ => Err(ShutdownModeParseError),
        }
    }
}

include!("../generated/native/sdk_shutdown_policy.rs");

impl Default for ShutdownPolicy {
    fn default() -> Self {
        Self::graceful()
    }
}

impl ShutdownPolicy {
    /// Returns the default all-graceful shutdown policy.
    pub const fn graceful() -> Self {
        Self {
            sigterm: ShutdownMode::Graceful,
            ctrl_c: ShutdownMode::Graceful,
            unknown: ShutdownMode::Graceful,
        }
    }

    /// Returns a policy with an explicit Ctrl-C mode override.
    pub const fn with_ctrl_c_mode(mut self, mode: ShutdownMode) -> Self {
        self.ctrl_c = mode;
        self
    }

    /// Returns a policy with an explicit SIGTERM mode override.
    pub const fn with_sigterm_mode(mut self, mode: ShutdownMode) -> Self {
        self.sigterm = mode;
        self
    }

    /// Returns the shutdown mode for a typed shutdown reason.
    pub const fn mode_for(self, reason: ShutdownReason) -> ShutdownMode {
        match reason {
            ShutdownReason::CtrlC => self.ctrl_c,
            ShutdownReason::Sigterm => self.sigterm,
            ShutdownReason::Drop => self.unknown,
            ShutdownReason::Unknown => self.unknown,
        }
    }
}

#[cfg(test)]
#[path = "policy_tests.rs"]
mod tests;
