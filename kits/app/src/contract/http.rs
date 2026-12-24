// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

include!("../generated/native/app_http_dto_convention.rs");

include!("../generated/native/app_http_route_contract.rs");

include!("../generated/native/sdk_contract_http.rs");

impl AppHttpRouteContract {
    /// Constructs a static HTTP route contract descriptor.
    pub const fn new(route_template: &'static str) -> Self {
        Self {
            route_template,
            convention: AppHttpDtoConvention::CompatibilityAdapter,
        }
    }

    /// Returns the route template.
    pub const fn route_template(self) -> &'static str {
        self.route_template
    }

    /// Returns the DTO convention for this route.
    pub const fn convention(self) -> AppHttpDtoConvention {
        self.convention
    }
}
