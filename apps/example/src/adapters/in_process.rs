// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! In-process typed port adapter for the example app.

use reallyme_example_contract::{
    ExampleContractError, ExamplePort, ExamplePortCall, HelloRequest, HelloResponse,
};

use crate::app::ExampleAppContext;

reallyme_example_contract::bind_example_api!(in_process_port);

impl ExamplePort for InProcessExamplePort {
    fn hello(&self, request: HelloRequest) -> ExamplePortCall<'_, HelloResponse> {
        Box::pin(async move {
            crate::app::hello(&self.context, request, None)
                .map_err(map_example_app_error_to_contract_error)
        })
    }
}

fn map_example_app_error_to_contract_error(
    error: crate::app::ExampleAppError,
) -> ExampleContractError {
    match error {
        crate::app::ExampleAppError::HelloDisabled => ExampleContractError::HelloDisabled,
        crate::app::ExampleAppError::MetricConfigurationInvalid => {
            ExampleContractError::MetricConfigurationInvalid
        }
        crate::app::ExampleAppError::DeadlineExceeded => ExampleContractError::DeadlineExceeded,
    }
}

#[cfg(test)]
#[path = "in_process_tests.rs"]
mod tests;
