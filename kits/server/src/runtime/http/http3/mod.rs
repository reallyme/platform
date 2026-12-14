// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! HTTP/3 shares listener policy, application services and shutdown with TCP.

mod connection;
mod exchange;
mod incoming_body;
mod listener;
mod request_transport;

pub(super) use connection::admit;
pub(super) use listener::{QuicListener, advertise};
