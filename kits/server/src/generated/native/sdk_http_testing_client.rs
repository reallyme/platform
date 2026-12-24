// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_http_testing_client.proto. Do not edit.

const _: fn(Router) -> TestServer = TestServer::new;

const _: fn(Router, usize, Duration) -> Result<TestServer, TestHttpErrorReason> =
    TestServer::with_limits;

const _: fn(&TestServer, Method, &str) -> TestRequest = TestServer::request;

const _: fn(&TestServer, &str) -> TestRequest = TestServer::get;

const _: fn(&TestServer, &str) -> TestRequest = TestServer::post;

const _: fn(&TestServer, &str) -> TestRequest = TestServer::options;
