// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::collections::BTreeMap;

use super::service_endpoint::AppServiceEndpointSourceDocument;

include!("../../generated/documents/raw_app_jsonc_config_document.rs");

include!("../../generated/documents/raw_cors_config.rs");

include!("../../generated/documents/raw_cookie_config.rs");

pub(super) type RawDownstreamEndpointConfig = AppServiceEndpointSourceDocument;
