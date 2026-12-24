// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use buffa::Message as _;
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

use super::generated::reallyme::platform::mcp::v1::{
    __buffa::oneof::worker_rpc_response::Outcome, WorkerRpcError, WorkerRpcResponse,
};

fn require_cleanup<T: Zeroize + ZeroizeOnDrop>() {}

#[test]
fn worker_responses_guard_both_outcomes_and_their_owner() {
    require_cleanup::<WorkerRpcResponse>();
    require_cleanup::<WorkerRpcError>();
    require_cleanup::<Outcome>();

    // Field 3 embeds an error string. Field 4 embeds a dynamic string value.
    for mut wire in [
        &b"\x1a\x08\x12\x06canary"[..],
        &b"\x22\x08\x1a\x06canary"[..],
    ] {
        let original = wire;
        let mut response = WorkerRpcResponse::decode(&mut wire).expect("valid response");
        assert!(response.outcome.is_some());
        assert!(!format!("{response:?}").contains("canary"));
        assert!(!format!("{:?}", response.outcome).contains("canary"));
        let encoded = Zeroizing::new(response.try_encode_to_vec().expect("bounded fixture"));
        assert_eq!(encoded.as_slice(), original);
        response.zeroize();
        assert!(response.outcome.is_none());
    }
}

#[test]
fn worker_responses_reject_truncated_and_invalid_nested_strings() {
    for mut wire in [&b"\x1a\x03\x12\x02x"[..], &b"\x22\x03\x1a\x01\xff"[..]] {
        assert!(WorkerRpcResponse::decode(&mut wire).is_err());
    }
}
