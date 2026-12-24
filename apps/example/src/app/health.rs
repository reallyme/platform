// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use reallyme_app_kit::{AppHealthContribution, ready_app_health_contribution};

use super::ExampleAppContext;

reallyme_example_contract::bind_example_api!(app_health);

fn app_health_impl(_context: &ExampleAppContext) -> AppHealthContribution {
    ready_app_health_contribution()
}
