// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! gRPC route composition that retains the names required by health checks.

use std::convert::Infallible;

use axum::response::IntoResponse;
use thiserror::Error;
use tonic::body::Body;
use tonic::codegen::http::Request;
use tonic::server::NamedService;
use tonic::service::Routes;
use tower::Service;

const MAX_STREAM_METHODS: usize = 1024;
const MAX_REGISTERED_SERVICES: usize = 64;
const MAX_SERVICE_NAME_BYTES: usize = 255;
const RUNTIME_HEALTH_SERVICE_NAME: &str = "grpc.health.v1.Health";

/// Stable reasons a gRPC route set cannot be composed safely.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GrpcAppRoutesErrorReason {
    /// A service name is not a canonical protobuf service identifier.
    InvalidServiceName,
    /// The service name is owned by the runtime health implementation.
    ReservedServiceName,
    /// A service name was registered twice.
    DuplicateServiceName,
    /// The route set exceeded its reviewed service count.
    TooManyServices,
}

/// Stream registration is independent of the published service error contract.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum GrpcStreamMethodErrorReason {
    /// A declared stream must reference a unique method on a registered service.
    #[error("invalid or duplicate gRPC stream method")]
    InvalidStreamMethod,
    /// The listener has too many streaming methods.
    #[error("gRPC stream method limit reached")]
    TooManyStreamMethods,
}

/// Typed gRPC route composition failure.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("invalid gRPC app routes")]
pub struct GrpcAppRoutesError {
    reason: GrpcAppRoutesErrorReason,
}

impl GrpcAppRoutesError {
    /// Returns the bounded reason without exposing service names.
    pub const fn reason(self) -> GrpcAppRoutesErrorReason {
        self.reason
    }
}

/// App-provided tonic routes with a complete, bounded health-service registry.
pub struct GrpcAppRoutes {
    routes: Routes,
    service_names: Vec<&'static str>,
    streaming: Vec<&'static str>,
}

impl GrpcAppRoutes {
    /// Creates an empty route set for hosts that currently serve health only.
    pub fn empty() -> Self {
        Self {
            routes: Routes::default(),
            service_names: Vec::new(),
            streaming: Vec::new(),
        }
    }

    /// Creates a route set with its first named service.
    pub fn new<S>(service: S) -> Result<Self, GrpcAppRoutesError>
    where
        S: Service<Request<Body>, Error = Infallible>
            + NamedService
            + Clone
            + Send
            + Sync
            + 'static,
        S::Response: IntoResponse,
        S::Future: Send + 'static,
    {
        Self::empty().add_service(service)
    }

    /// Adds a service and registers its canonical name for gRPC health.
    pub fn add_service<S>(mut self, service: S) -> Result<Self, GrpcAppRoutesError>
    where
        S: Service<Request<Body>, Error = Infallible>
            + NamedService
            + Clone
            + Send
            + Sync
            + 'static,
        S::Response: IntoResponse,
        S::Future: Send + 'static,
    {
        let name = S::NAME;
        if !valid_service_name(name) {
            return Err(GrpcAppRoutesError {
                reason: GrpcAppRoutesErrorReason::InvalidServiceName,
            });
        }
        if name == RUNTIME_HEALTH_SERVICE_NAME {
            return Err(GrpcAppRoutesError {
                reason: GrpcAppRoutesErrorReason::ReservedServiceName,
            });
        }
        if self.service_names.contains(&name) {
            return Err(GrpcAppRoutesError {
                reason: GrpcAppRoutesErrorReason::DuplicateServiceName,
            });
        }
        if self.service_names.len() >= MAX_REGISTERED_SERVICES {
            return Err(GrpcAppRoutesError {
                reason: GrpcAppRoutesErrorReason::TooManyServices,
            });
        }
        self.routes = self.routes.add_service(service);
        self.service_names.push(name);
        Ok(self)
    }

    /// Declare an app-owned streaming method. Host-supplied rate and size
    /// policies remain in force regardless of declaration order.
    pub fn with_streaming_method(
        mut self,
        path: &'static str,
    ) -> Result<Self, GrpcStreamMethodErrorReason> {
        let valid = path
            .strip_prefix('/')
            .and_then(|p| p.split_once('/'))
            .is_some_and(|(service, method)| {
                self.service_names.contains(&service)
                    && !method.contains('.')
                    && valid_service_name(method)
            });
        if !valid || self.streaming.contains(&path) {
            return Err(GrpcStreamMethodErrorReason::InvalidStreamMethod);
        }
        if self.streaming.len() >= MAX_STREAM_METHODS {
            return Err(GrpcStreamMethodErrorReason::TooManyStreamMethods);
        }
        self.streaming.push(path);
        Ok(self)
    }

    pub(super) fn apply_streaming_methods(&self, policies: &mut Vec<super::GrpcMethodPolicy>) {
        for &path in &self.streaming {
            if let Some(policy) = policies.iter_mut().find(|p| p.method() == path) {
                *policy = policy.clone().with_streaming();
            } else {
                policies.push(
                    super::GrpcMethodPolicy::new(path.to_owned(), None, None).with_streaming(),
                );
            }
        }
    }

    pub(super) fn into_parts(self) -> (Routes, Vec<&'static str>) {
        (self.routes, self.service_names)
    }
}

fn valid_service_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    if bytes.is_empty() || bytes.len() > MAX_SERVICE_NAME_BYTES {
        return false;
    }
    let mut segment_start = true;
    for byte in bytes {
        if *byte == b'.' {
            if segment_start {
                return false;
            }
            segment_start = true;
            continue;
        }
        let valid = if segment_start {
            byte.is_ascii_alphabetic() || *byte == b'_'
        } else {
            byte.is_ascii_alphanumeric() || *byte == b'_'
        };
        if !valid {
            return false;
        }
        segment_start = false;
    }
    !segment_start
}

#[cfg(test)]
#[path = "app_routes_tests.rs"]
mod tests;
