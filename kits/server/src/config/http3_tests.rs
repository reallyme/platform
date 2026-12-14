// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::Http3ServerConfig;
#[cfg(not(feature = "http3"))]
use crate::config::{ConfigError, ConfigValidationErrorReason, Http3ServerConfigField};

#[test]
fn http3_is_disabled_by_default() {
    assert!(!Http3ServerConfig::default().enabled());
    assert!(!Http3ServerConfig::disabled().enabled());
}

#[test]
#[cfg(feature = "http3")]
fn http3_requires_explicit_opt_in() {
    assert!(Http3ServerConfig::enable().unwrap().enabled());
}

#[test]
#[cfg(not(feature = "http3"))]
fn http3_enable_fails_closed_without_support() {
    assert_eq!(
        Http3ServerConfig::enable(),
        Err(ConfigError::InvalidHttp3ServerConfig {
            field: Http3ServerConfigField::Enabled,
            reason: ConfigValidationErrorReason::UnsupportedProtocol,
        })
    );
}
