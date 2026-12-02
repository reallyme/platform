// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use reallyme_example_contract::{ExamplePort, HelloRequest};

use super::InProcessExamplePort;
use crate::app::{ExampleAppConfig, new_context};
use crate::ports::ExamplePorts;

fn local_context() -> crate::app::ExampleAppContext {
    new_context(ExampleAppConfig::new(true), ExamplePorts::unconfigured())
}

#[tokio::test]
async fn in_process_port_calls_same_app_core() {
    let port = InProcessExamplePort::new(local_context());
    let response = port
        .hello(HelloRequest)
        .await
        .expect("example app should serve");

    assert_eq!(response.body(), "hello from example-app");
}

#[test]
fn in_process_errors_preserve_application_reasons() {
    use crate::app::ExampleAppError;
    for error in [
        ExampleAppError::HelloDisabled,
        ExampleAppError::MetricConfigurationInvalid,
        ExampleAppError::DeadlineExceeded,
    ] {
        let contract = super::map_example_app_error_to_contract_error(error);
        assert_eq!(contract.reason(), error.kind().reason());
    }
}
