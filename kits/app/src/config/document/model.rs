// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use serde::de::DeserializeOwned;

use super::cookies::AppCookieConfig;
use super::cors::AppCorsConfig;
use super::downstream::AppDownstreamConfig;
use super::error::{AppConfigDocumentError, AppConfigDocumentErrorReason, AppConfigDocumentField};
use super::raw::RawAppJsoncConfigDocument;
use super::url::AppBaseUrl;
use crate::config::parse_jsonc_config;

include!("../../generated/documents/app_jsonc_config_document.rs");

impl<TCustom> AppJsoncConfigDocument<TCustom> {
    /// Parses and validates a standard app JSONC config document.
    pub fn from_jsonc_str(value: &str) -> Result<Self, AppConfigDocumentError>
    where
        TCustom: DeserializeOwned,
    {
        let raw =
            parse_jsonc_config::<RawAppJsoncConfigDocument<TCustom>>(value).map_err(|error| {
                AppConfigDocumentError::new(AppConfigDocumentErrorReason::Parse {
                    reason: error.reason(),
                })
            })?;

        Self::try_from(raw)
    }
}

impl<TCustom> TryFrom<RawAppJsoncConfigDocument<TCustom>> for AppJsoncConfigDocument<TCustom> {
    type Error = AppConfigDocumentError;

    fn try_from(raw: RawAppJsoncConfigDocument<TCustom>) -> Result<Self, Self::Error> {
        if raw.reflection_enabled {
            return Err(AppConfigDocumentError::new(
                AppConfigDocumentErrorReason::ReflectionNotSupported,
            )
            .with_field(AppConfigDocumentField::ReflectionEnabled));
        }

        Ok(Self {
            public_base_url: raw
                .public_base_url
                .map(AppBaseUrl::new)
                .transpose()
                .map_err(|error| error.with_field(AppConfigDocumentField::PublicBaseUrl))?,
            cors: AppCorsConfig::try_from(raw.cors)
                .map_err(|error| error.with_field(AppConfigDocumentField::CorsAllowedOrigins))?,
            cookies: raw
                .cookies
                .map(AppCookieConfig::try_from)
                .transpose()
                .map_err(|error| {
                    let field = match error.reason() {
                        AppConfigDocumentErrorReason::InvalidCookieDomain => {
                            AppConfigDocumentField::CookiesDomain
                        }
                        AppConfigDocumentErrorReason::InvalidCookieSameSitePolicy => {
                            AppConfigDocumentField::CookiesSameSitePolicy
                        }
                        AppConfigDocumentErrorReason::CookieSameSiteNoneRequiresSecure => {
                            AppConfigDocumentField::CookiesSecure
                        }
                        _ => AppConfigDocumentField::Document,
                    };
                    error.with_field(field)
                })?,
            reflection_enabled: raw.reflection_enabled,
            downstream: AppDownstreamConfig::try_from(raw.downstream)
                .map_err(|error| error.with_field(AppConfigDocumentField::Downstream))?,
            custom: raw.custom,
        })
    }
}

/// Parses and validates a standard app JSONC config document.
pub fn parse_app_jsonc_config_document<TCustom>(
    value: &str,
) -> Result<AppJsoncConfigDocument<TCustom>, AppConfigDocumentError>
where
    TCustom: DeserializeOwned,
{
    AppJsoncConfigDocument::from_jsonc_str(value)
}

include!("../../generated/documents/no_app_custom_config.rs");
