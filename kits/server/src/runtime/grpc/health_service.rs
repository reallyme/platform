// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Standard gRPC health behavior for registered and unknown service names.

use std::pin::Pin;
use std::sync::Arc;

use futures_util::{Stream, StreamExt, stream};
use tonic::{Request, Response, Status};
use tonic_health::pb::HealthCheckRequest;
use tonic_health::pb::HealthCheckResponse;
use tonic_health::pb::health_check_response::ServingStatus;
use tonic_health::pb::health_server::Health;
use tonic_health::server::HealthService;

use crate::grpc::GrpcHealthServingStatus;
use crate::health::{GrpcServingStatus, Readiness, ReadinessWatcher, readiness_check};
use crate::task::ShutdownToken;

/// Tonic-health returns NOT_FOUND for an unknown Watch, while the health
/// protocol requires an open stream starting with SERVICE_UNKNOWN.
#[derive(Clone)]
pub(super) struct RuntimeHealthService {
    inner: Arc<HealthService>,
}

impl RuntimeHealthService {
    pub(super) fn new(inner: HealthService) -> Self {
        Self {
            inner: Arc::new(inner),
        }
    }
}

#[tonic::async_trait]
impl Health for RuntimeHealthService {
    async fn check(
        &self,
        request: Request<HealthCheckRequest>,
    ) -> Result<Response<HealthCheckResponse>, Status> {
        self.inner.check(request).await
    }

    type WatchStream =
        Pin<Box<dyn Stream<Item = Result<HealthCheckResponse, Status>> + Send + 'static>>;

    async fn watch(
        &self,
        request: Request<HealthCheckRequest>,
    ) -> Result<Response<Self::WatchStream>, Status> {
        match self.inner.watch(request).await {
            Ok(response) => Ok(response.map(|stream| Box::pin(stream) as Self::WatchStream)),
            Err(status) if status.code() == tonic::Code::NotFound => {
                let unknown = HealthCheckResponse {
                    status: ServingStatus::ServiceUnknown as i32,
                };
                // Service registration is fixed before the listener starts.
                // Keep the unknown stream open until the client or server
                // closes it, as required by the gRPC health protocol.
                let stream = stream::once(async move { Ok(unknown) }).chain(stream::pending());
                Ok(Response::new(Box::pin(stream)))
            }
            Err(status) => Err(status),
        }
    }
}

pub(super) async fn set_registered_health_status(
    reporter: &mut crate::grpc::GrpcHealthReporter,
    readiness: &Readiness,
    service_names: &[&'static str],
) {
    publish_status(
        reporter,
        service_names,
        grpc_health_status_for_readiness(readiness),
    )
    .await;
}

// The empty service name represents the whole server. It must transition
// with every named service on readiness changes and both shutdown paths.
pub(super) async fn publish_status(
    reporter: &mut crate::grpc::GrpcHealthReporter,
    service_names: &[&'static str],
    status: GrpcHealthServingStatus,
) {
    reporter.set_service_status("", status).await;
    for service_name in service_names {
        reporter.set_service_status(service_name, status).await;
    }
}

pub(super) fn grpc_health_status_for_readiness(readiness: &Readiness) -> GrpcHealthServingStatus {
    match readiness_check(readiness).grpc_serving_status() {
        GrpcServingStatus::Serving => GrpcHealthServingStatus::Serving,
        GrpcServingStatus::NotServing => GrpcHealthServingStatus::NotServing,
    }
}

pub(super) async fn sync_grpc_health_with_readiness(
    mut reporter: crate::grpc::GrpcHealthReporter,
    readiness: Readiness,
    mut watcher: ReadinessWatcher,
    service_names: &[&'static str],
    mut shutdown: ShutdownToken,
) {
    loop {
        tokio::select! {
            state = watcher.changed() => {
                if state.is_err() {
                    return;
                }
                set_registered_health_status(&mut reporter, &readiness, service_names).await;
            }
            _reason = shutdown.cancelled() => {
                publish_status(&mut reporter, service_names, GrpcHealthServingStatus::NotServing).await;
                return;
            }
        }
    }
}

#[cfg(test)]
#[path = "health_service_tests.rs"]
mod tests;
