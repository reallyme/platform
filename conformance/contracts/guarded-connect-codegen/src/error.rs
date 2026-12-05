// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: AGPL-3.0-only
//
// Alternative commercial licensing is available from ReallyMe Technologies Limited.
// See LICENSE.md for details.

#[derive(Debug, thiserror::Error)]
pub enum ErrorReason {
    #[error("plugin input exceeds its resource limit")]
    InputLimit,
    #[error("could not read the plugin input")]
    Input,
    #[error("invalid plugin request")]
    Request,
    #[error("client-streaming guarded contracts are not supported")]
    ClientStreaming,
    #[error("the pinned Connect generator is unavailable")]
    Generator,
    #[error("the Connect generator failed")]
    Generation,
    #[error("invalid Connect generator response")]
    Response,
    #[error("unsupported generated Rust syntax")]
    Syntax,
    #[error("the Connect generator contract changed")]
    Contract,
    #[error("could not write the plugin output")]
    Output,
}

impl ErrorReason {
    pub const fn message(&self) -> &'static str {
        match self {
            Self::InputLimit => "plugin input exceeds its resource limit",
            Self::Input => "could not read the plugin input",
            Self::Request => "invalid plugin request",
            Self::ClientStreaming => "client-streaming guarded contracts are not supported",
            Self::Generator => "the pinned Connect generator is unavailable",
            Self::Generation => "the Connect generator failed",
            Self::Response => "invalid Connect generator response",
            Self::Syntax => "unsupported generated Rust syntax",
            Self::Contract => "the Connect generator contract changed",
            Self::Output => "could not write the plugin output",
        }
    }
}
