// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::error::Error as StdError;

use tonic::metadata::MetadataMap;
use tonic::service::Interceptor;
use tonic::{Request, Status};

use crate::authn::Principal;

use super::metadata::attach_correlation_ids;
use super::status::ToGrpcStatus;

#[path = "authorize_call.rs"]
mod binding;

include!("../generated/native/sdk_grpc_interceptors.rs");

impl Interceptor for GrpcCorrelationInterceptor {
    fn call(&mut self, mut request: Request<()>) -> Result<Request<()>, Status> {
        attach_correlation_ids(&mut request).map_err(|error| error.to_grpc_status())?;
        Ok(request)
    }
}

impl<Policy> Interceptor for GrpcAuthenticationInterceptor<Policy>
where
    Policy: GrpcAuthenticationPolicy,
{
    fn call(&mut self, mut request: Request<()>) -> Result<Request<()>, Status> {
        let principal = self
            .policy
            .authenticate(request.metadata())
            .map_err(|error| error.to_grpc_status())?;
        request.extensions_mut().insert(principal);
        Ok(request)
    }
}

impl<Policy> Interceptor for GrpcAuthorizationInterceptor<Policy>
where
    Policy: GrpcAuthorizationPolicy,
{
    fn call(&mut self, request: Request<()>) -> Result<Request<()>, Status> {
        let principal = request
            .extensions()
            .get::<Principal>()
            .ok_or_else(|| Status::unauthenticated("principal missing"))?;
        self.policy
            .authorize(principal, request.metadata())
            .map_err(|error| error.to_grpc_status())?;
        Ok(request)
    }
}

/// One composable interceptor that binds authorization to the authenticated principal.
#[derive(Clone)]
pub struct GrpcSecurityInterceptor<Authentication, Authorization> {
    authentication: GrpcAuthenticationInterceptor<Authentication>,
    authorization: GrpcAuthorizationInterceptor<Authorization>,
}

impl<Authentication, Authorization> GrpcSecurityInterceptor<Authentication, Authorization> {
    /// Creates a security interceptor from typed policies.
    pub fn new(authentication: Authentication, authorization: Authorization) -> Self {
        Self {
            authentication: GrpcAuthenticationInterceptor::new(authentication),
            authorization: GrpcAuthorizationInterceptor::new(authorization),
        }
    }
}

impl<Authentication, Authorization> Interceptor
    for GrpcSecurityInterceptor<Authentication, Authorization>
where
    Authentication: GrpcAuthenticationPolicy,
    Authorization: GrpcAuthorizationPolicy,
{
    fn call(&mut self, mut request: Request<()>) -> Result<Request<()>, Status> {
        let metadata = request.metadata();
        let principal = binding::authorize_call(
            || {
                self.authentication
                    .policy
                    .authenticate(metadata)
                    .map_err(|error| error.to_grpc_status())
            },
            |principal| {
                self.authorization
                    .policy
                    .authorize(principal, metadata)
                    .map_err(|error| error.to_grpc_status())
            },
        )?;
        request.extensions_mut().insert(principal);
        Ok(request)
    }
}

#[cfg(test)]
#[path = "interceptors_tests.rs"]
mod tests;
