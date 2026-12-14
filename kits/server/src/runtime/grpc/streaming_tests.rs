// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::{GrpcAppRoutes, GrpcServerSpec, serve_health_grpc};
use crate::runtime::http2_fixture::identities;
use crate::{
    config::{BindAddress, GrpcServerConfig},
    health::Readiness,
    runtime::VerifiedClientCertificate,
    startup::TaskName,
    task::ShutdownController,
};
use axum::body::Bytes;
use futures_util::{StreamExt, future::BoxFuture, stream};
use http_body::Frame;
use http_body_util::{BodyExt, StreamBody};
use hyper::{Request, Response, client::conn::http2};
use hyper_util::rt::{TokioExecutor, TokioIo};
use rustls::pki_types::CertificateDer;
use std::{
    convert::Infallible,
    task::{Context, Poll},
    time::Duration,
};
use tokio::net::{TcpListener, TcpStream};
use tokio_rustls::TlsConnector;
use tonic::{
    Status, Streaming,
    body::Body,
    server::{ClientStreamingService, Grpc, NamedService, StreamingService},
};
use tonic_health::pb::HealthCheckRequest;
use tower::Service;

const BIDI: &str = "/test.v1.Feed/Echo";
const UPLOAD: &str = "/test.v1.Feed/Upload";
const MESSAGE: &[u8] = &[0; 5];

#[derive(Clone)]
struct Feed(CertificateDer<'static>);

impl NamedService for Feed {
    const NAME: &'static str = "test.v1.Feed";
}

impl Service<Request<Body>> for Feed {
    type Response = Response<Body>;
    type Error = Infallible;
    type Future = BoxFuture<'static, Result<Self::Response, Self::Error>>;

    fn poll_ready(&mut self, _: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        Poll::Ready(Ok(()))
    }

    fn call(&mut self, request: Request<Body>) -> Self::Future {
        let peer = request
            .extensions()
            .get::<VerifiedClientCertificate>()
            .unwrap();
        assert_eq!(peer.leaf(), &self.0);
        let security = request
            .extensions()
            .get::<crate::http::VerifiedTransportSecurity>()
            .unwrap();
        assert!(security.is_mutual_tls_verified());
        let service = self.clone();
        Box::pin(async move {
            let mut codec = Grpc::new(tonic_prost::ProstCodec::default());
            let response = match request.uri().path() {
                BIDI => codec.streaming(service, request).await,
                UPLOAD => codec.client_streaming(service, request).await,
                _ => Status::unimplemented("unknown method").into_http(),
            };
            Ok(response)
        })
    }
}

impl StreamingService<HealthCheckRequest> for Feed {
    type Response = HealthCheckRequest;
    type ResponseStream = Streaming<HealthCheckRequest>;
    type Future = BoxFuture<'static, Result<tonic::Response<Self::ResponseStream>, Status>>;

    fn call(&mut self, request: tonic::Request<Self::ResponseStream>) -> Self::Future {
        Box::pin(async move { Ok(tonic::Response::new(request.into_inner())) })
    }
}

impl ClientStreamingService<HealthCheckRequest> for Feed {
    type Response = HealthCheckRequest;
    type Future = BoxFuture<'static, Result<tonic::Response<Self::Response>, Status>>;

    fn call(&mut self, request: tonic::Request<Streaming<Self::Response>>) -> Self::Future {
        Box::pin(async move {
            let mut messages = request.into_inner();
            assert!(messages.message().await?.is_some());
            assert!(messages.message().await?.is_some());
            assert!(messages.message().await?.is_none());
            Ok(tonic::Response::new(HealthCheckRequest::default()))
        })
    }
}

async fn send_stream(connector: TlsConnector, address: std::net::SocketAddr, path: &'static str) {
    let tcp = TcpStream::connect(address).await.unwrap();
    let socket = connector
        .connect("localhost".try_into().unwrap(), tcp)
        .await
        .unwrap();
    let (mut sender, connection) = http2::handshake(TokioExecutor::new(), TokioIo::new(socket))
        .await
        .unwrap();
    let client = async {
        let first = stream::iter([Ok::<_, Infallible>(Frame::data(Bytes::from_static(
            MESSAGE,
        )))]);
        let (release, wait) = tokio::sync::oneshot::channel();
        let second = stream::once(async move {
            wait.await.unwrap();
            Ok(Frame::data(Bytes::from_static(MESSAGE)))
        });
        let request = Request::post(format!(
            "https://localhost:{port}{path}",
            port = address.port()
        ))
        .version(hyper::Version::HTTP_2)
        .header("content-type", "application/grpc")
        .header("te", "trailers")
        .body(StreamBody::new(first.chain(second).boxed()))
        .unwrap();
        let response = sender.send_request(request);
        let mut body = if path == BIDI {
            let mut body = response.await.unwrap().into_body();
            let frame = body.frame().await.unwrap().unwrap().into_data().unwrap();
            assert_eq!(&frame[..], MESSAGE);
            release.send(()).unwrap();
            body
        } else {
            release.send(()).unwrap();
            response.await.unwrap().into_body()
        };
        let frame = body.frame().await.unwrap().unwrap().into_data().unwrap();
        assert_eq!(&frame[..], MESSAGE);
        let trailers = body
            .frame()
            .await
            .unwrap()
            .unwrap()
            .into_trailers()
            .unwrap();
        assert_eq!(trailers["grpc-status"], "0");
    };
    tokio::select! {
        _ = connection => panic!("connection ended before trailers"),
        () = client => {}
    }
}

#[tokio::test]
async fn native_mtls_carries_tonic_client_and_bidirectional_streams() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let (tls, connector, client) = identities();
    let routes = GrpcAppRoutes::new(Feed(client))
        .unwrap()
        .with_streaming_method(BIDI)
        .unwrap()
        .with_streaming_method(UPLOAD)
        .unwrap();
    let config = GrpcServerConfig::new(BindAddress::new(address).unwrap());
    let spec = GrpcServerSpec::with_routes(TaskName::new("grpc").unwrap(), config, routes)
        .with_mutual_tls(tls);
    let policy = spec.serve_policy();
    let (routes, names) = spec.into_routes();
    let controller = ShutdownController::new();
    let server = serve_health_grpc(
        listener,
        routes,
        names,
        Readiness::new(),
        policy,
        config.concurrency_limit(),
        controller.token(),
    );
    let client = async {
        send_stream(connector.clone(), address, BIDI).await;
        send_stream(connector, address, UPLOAD).await;
    };
    tokio::select! {
        _ = server => panic!("listener exited early"),
        result = tokio::time::timeout(Duration::from_secs(7), client) => result.unwrap(),
    }
}
