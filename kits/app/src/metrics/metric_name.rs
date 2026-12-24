// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::fmt;

use crate::error::{AppKitError, AppKitField};
use crate::name_validator::{NameValidation, validate_name};

const MAX_METRIC_NAME_BYTES: usize = 64;

include!("../generated/native/sdk_metrics_metric_name.rs");

impl AppMetricName {
    /// Constructs a validated app metric name.
    pub fn new(value: impl Into<String>) -> Result<Self, AppKitError> {
        let value = value.into();
        validate_metric_token(value.as_str(), AppKitField::MetricName)?;

        Ok(Self(value))
    }

    /// Returns the validated metric name.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl fmt::Debug for AppMetricName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_tuple("AppMetricName")
            .field(&self.0)
            .finish()
    }
}

include!("../generated/native/app_metric_name.rs");

pub(crate) fn validate_metric_token(value: &str, field: AppKitField) -> Result<(), AppKitError> {
    let rules = NameValidation::new(b"_", b"_", MAX_METRIC_NAME_BYTES, false);
    validate_name(value, field, &rules)
}

#[cfg(test)]
#[path = "metric_name_tests.rs"]
mod tests;
