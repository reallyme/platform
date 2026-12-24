// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::fmt;

use crate::error::{AppKitError, AppKitField};

use super::metric_name::validate_metric_token;

include!("../generated/native/sdk_metrics_namespace.rs");

impl AppMetricNamespace {
    /// Constructs a validated app metric namespace.
    pub fn new(value: impl Into<String>) -> Result<Self, AppKitError> {
        let value = value.into();
        validate_metric_token(value.as_str(), AppKitField::MetricNamespace)?;

        Ok(Self(value))
    }

    /// Returns the validated metric namespace.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl fmt::Debug for AppMetricNamespace {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_tuple("AppMetricNamespace")
            .field(&self.0)
            .finish()
    }
}

include!("../generated/native/app_metric_namespace.rs");
