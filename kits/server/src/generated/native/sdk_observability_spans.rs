// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_observability_spans.proto. Do not edit.

const _: fn(&TaskName) -> Span = self::background_task_span;

type HttpRequestSpanSignature =
    fn(&Method, Option<&str>, Option<RequestId>, Option<TraceId>) -> Span;
const _: HttpRequestSpanSignature = self::http_request_span;

type GrpcRequestSpanSignature = fn(&str, &str, Option<RequestId>, Option<TraceId>) -> Span;
const _: GrpcRequestSpanSignature = self::grpc_request_span;
