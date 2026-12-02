// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use connectrpc::ErrorCode;

use super::map_example_app_error_to_connect_error;
use crate::app::ExampleAppError;

#[test]
fn app_error_categories_map_to_distinct_connect_statuses() {
    assert_eq!(
        map_example_app_error_to_connect_error(ExampleAppError::HelloDisabled).code,
        ErrorCode::PermissionDenied
    );
    assert_eq!(
        map_example_app_error_to_connect_error(ExampleAppError::MetricConfigurationInvalid).code,
        ErrorCode::Internal
    );
    assert_eq!(
        map_example_app_error_to_connect_error(ExampleAppError::DeadlineExceeded).code,
        ErrorCode::DeadlineExceeded
    );
}

#[test]
fn connect_details_retain_every_application_failure_reason() {
    use buffa::{Message as _, MessageName as _};
    use reallyme_example_contract::generated::proto::reallyme::example::v1::Failure;
    for error in [
        ExampleAppError::HelloDisabled,
        ExampleAppError::MetricConfigurationInvalid,
        ExampleAppError::DeadlineExceeded,
    ] {
        let response = map_example_app_error_to_connect_error(error);
        assert_eq!(response.details.len(), 1);
        let detail: reallyme_app_kit::http_contract::ErrorDetail = serde_json::from_value(
            serde_json::to_value(&response.details[0]).expect("Connect detail JSON"),
        )
        .expect("shared detail shape");
        assert_eq!(detail.r#type, Failure::FULL_NAME);
        let failure = Failure::decode(&mut detail.value.as_slice()).expect("failure protobuf");
        assert_eq!(failure.reason.as_known(), Some(error.kind().reason()));
    }
}
