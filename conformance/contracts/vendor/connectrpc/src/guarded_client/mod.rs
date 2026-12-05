// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: Apache-2.0

//! Client entry points retaining decoded bodies in private wiping owners.

mod call;
mod stream;

pub use call::{call_server_stream, call_unary};
pub use stream::ServerStream;
