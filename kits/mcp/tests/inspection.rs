// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use reallyme_app_kit::mcp_contract::RequestValidation;
use reallyme_mcp_kit::{McpRequestLimit, McpRequestProfile, inspect_mcp_request};

fn inspect(body: &[u8]) -> RequestValidation {
    inspect_mcp_request(
        body,
        McpRequestLimit::default(),
        McpRequestProfile::Stateless,
        None,
    )
}

#[test]
fn omitted_id_is_a_notification_but_explicit_null_is_invalid() {
    assert_eq!(
        inspect(br#"{"jsonrpc":"2.0","method":"ping","extra":{"nested":[null]}}"#),
        RequestValidation::Accepted
    );
    for invalid in [
        br#"{"jsonrpc":"2.0","method":"ping","id":null}"#.as_slice(),
        br#"{"jsonrpc":"2.0","method":"ping","params":null}"#,
        br#"{"jsonrpc":"2.0","method":"ping","id":1,"\u0069d":2}"#,
        br#"{"jsonrpc":"2.0","method":"ping","id":9007199254740992}"#,
        br#"{"jsonrpc":"2.0","method":"ping","error":null}"#,
    ] {
        assert_eq!(inspect(invalid), RequestValidation::InvalidRequest);
    }
}

#[test]
fn invalid_arguments_preserve_the_tool_error_classification() {
    assert_eq!(
        inspect(br#"{"jsonrpc":"2.0","method":"tools/call","id":1,"params":{"name":"query"}}"#),
        RequestValidation::Accepted
    );
    for invalid in [
        br#"{"jsonrpc":"2.0","method":"tools/call","id":1,"params":{"name":"query","arguments":null}}"#.as_slice(),
        br#"{"jsonrpc":"2.0","method":"tools/call","id":1,"params":{"name":"query","arguments":{"a":1,"a":2}}}"#,
    ] {
        assert_eq!(inspect(invalid), RequestValidation::InvalidToolArguments);
    }
}
