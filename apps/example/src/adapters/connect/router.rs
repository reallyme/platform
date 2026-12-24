// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::sync::Arc;

use connectrpc::Router;
use reallyme_example_contract::generated::connect::reallyme::example::v1::ExampleServiceExt;

use crate::app::ExampleAppContext;

use super::service::ExampleConnectService;

reallyme_example_contract::bind_example_api!(connect_router);

fn connect_router_impl(context: ExampleAppContext) -> Router {
    Arc::new(ExampleConnectService::new(context)).register(Router::new())
}

#[cfg(test)]
#[path = "router_tests.rs"]
mod tests;
