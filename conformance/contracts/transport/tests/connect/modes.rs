// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::{sync::Arc, time::Duration};

use axum::{
    Router,
    http::{Request, Version},
};
use bytes::{Bytes, BytesMut};
use connectrpc::{
    client::{ClientConfig, ServiceTransport},
    codec,
    envelope::Envelope,
};
use platform_transport_conformance::generated::{
    connect::reallyme::conformance::v1::{TransportServiceClient, TransportServiceExt},
    proto::reallyme::conformance::v1::{
        CollectRequest, CollectResponse, EchoRequest, WatchRequest, WatchResponse,
    },
    rpc::{TRANSPORT_COLLECT_RPC_PATH as COLLECT, TRANSPORT_WATCH_RPC_PATH as WATCH},
};
use reallyme_server_kit::http::{
    HttpListenerName, HttpListenerVisibility, HttpRoutePrefix, HttpRouteVisibility,
    HttpRouteVisibilityPolicy, HttpRouteVisibilityRule, RequestBodyLimitBytes,
    apply_standard_router_layers, route_visibility_layer,
};
use tower::ServiceExt;

use super::{ECHO, Fixture, assert_finished, echo_message, listener_config};

// Exercise the same generated methods over each negotiated transport.
pub(super) fn requests() -> [(&'static str, Bytes); 2] {
    let watch = codec::encode_proto(&WatchRequest::default()).unwrap();
    let collect = codec::encode_proto(&CollectRequest::default()).unwrap();
    let message = Envelope::data(collect).encode();
    [
        (WATCH, Envelope::data(watch).encode()),
        (COLLECT, message.repeat(2).into()),
    ]
}

pub(super) fn assert_response(path: &str, reply: &[u8]) {
    let mut bytes = BytesMut::from(reply);
    if path == WATCH {
        for sequence in [1, 2] {
            let frame = Envelope::decode(&mut bytes).unwrap().unwrap();
            assert!(!frame.is_end_stream());
            assert_eq!(
                codec::decode_proto::<WatchResponse>(&frame.data)
                    .unwrap()
                    .sequence,
                sequence
            );
        }
    } else {
        assert_eq!(path, COLLECT);
        let frame = Envelope::decode(&mut bytes).unwrap().unwrap();
        assert!(!frame.is_end_stream());
        assert_eq!(
            codec::decode_proto::<CollectResponse>(&frame.data)
                .unwrap()
                .count,
            2
        );
    }
    assert_finished(&bytes);
}

#[tokio::test]
async fn duplex_delivers_before_eof_and_reports_route_budget_exhaustion() {
    let limit = RequestBodyLimitBytes::new(echo_message(1).len()).unwrap();
    let policy = HttpRouteVisibilityPolicy::allow_by_default(vec![
        HttpRouteVisibilityRule::exact(
            HttpRoutePrefix::new(ECHO).unwrap(),
            HttpRouteVisibility::PublicOnly,
        )
        .with_request_body_limit(Some(limit)),
    ])
    .unwrap();
    let layer = route_visibility_layer(
        HttpListenerName::new("public").unwrap(),
        HttpListenerVisibility::Public,
        None,
        Arc::new(Vec::new()),
        &policy,
    );
    let rpc = Arc::new(Fixture).register(connectrpc::Router::new());
    let router = Router::new()
        .fallback_service(rpc.into_axum_service())
        .layer(layer);
    let app =
        apply_standard_router_layers(router, &listener_config("127.0.0.1:8443".parse().unwrap()));
    let transport = ServiceTransport::new(app.map_request(
        |mut request: Request<connectrpc::client::ClientBody>| {
            *request.version_mut() = Version::HTTP_2;
            request
        },
    ));
    let config = ClientConfig::new("https://localhost".parse().unwrap());
    let client = TransportServiceClient::new(transport, config);
    tokio::time::timeout(Duration::from_secs(3), async {
        let mut echo = client.echo().await.unwrap();
        let message = |sequence| EchoRequest {
            sequence,
            ..Default::default()
        };
        echo.send(message(1)).await.unwrap();
        assert_eq!(echo.message().await.unwrap().unwrap().view().sequence, 1);
        echo.send(message(2)).await.unwrap();
        // Connect reports request body read failures in its terminal envelope.
        assert!(matches!(
            echo.message().await,
            Err(error) if error.code == connectrpc::ErrorCode::Internal
        ));
    })
    .await
    .unwrap();
}
