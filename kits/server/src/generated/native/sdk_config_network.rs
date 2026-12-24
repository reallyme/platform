// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_config_network.proto. Do not edit.

/// Validated network port.
///
/// # Examples
///
/// ```rust
/// use reallyme_server_kit::config::NetworkPort;
///
/// let port = NetworkPort::new(8443)?;
///
/// assert_eq!(port.as_u16(), 8443);
/// # Ok::<(), reallyme_server_kit::config::ConfigError>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NetworkPort(u16);

/// Validated network bind address.
///
/// # Examples
///
/// ```rust
/// use std::net::{IpAddr, Ipv4Addr, SocketAddr, SocketAddrV4};
///
/// use reallyme_server_kit::config::BindAddress;
///
/// let bind_address =
///     BindAddress::new(SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 8080)))?;
///
/// assert_eq!(bind_address.port().as_u16(), 8080);
/// assert_eq!(bind_address.ip_addr(), IpAddr::V4(Ipv4Addr::LOCALHOST));
/// # Ok::<(), reallyme_server_kit::config::ConfigError>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BindAddress(SocketAddr);

const _: fn(u16) -> Result<NetworkPort, ConfigError> = NetworkPort::new;

const _: fn(NetworkPort) -> u16 = NetworkPort::as_u16;

const _: fn(SocketAddr) -> Result<BindAddress, ConfigError> = BindAddress::new;

const _: fn(BindAddress) -> SocketAddr = BindAddress::as_socket_addr;

const _: fn(BindAddress) -> IpAddr = BindAddress::ip_addr;

const _: fn(BindAddress) -> NetworkPort = BindAddress::port;
