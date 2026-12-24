import type { GenEnum, GenFile, GenMessage } from '@bufbuild/protobuf/codegenv2';
import type { Value } from '@bufbuild/protobuf/wkt';
import type { Message } from '@bufbuild/protobuf';
/**
 * Describes the file reallyme/platform/http/v1/http.proto.
 */
export declare const file_reallyme_platform_http_v1_http: GenFile;
/**
 * @generated from message reallyme.platform.http.v1.HealthResponse
 */
export type HealthResponse = Message<'reallyme.platform.http.v1.HealthResponse'> & {
  /**
   * @generated from field: reallyme.platform.http.v1.HealthKind kind = 1;
   */
  kind: HealthKind;
  /**
   * @generated from field: reallyme.platform.http.v1.HealthStatus status = 2;
   */
  status: HealthStatus;
  /**
   * @generated from field: optional reallyme.platform.http.v1.LivenessState liveness = 3;
   */
  liveness?: LivenessState | undefined;
  /**
   * @generated from field: optional reallyme.platform.http.v1.ReadinessState readiness = 4;
   */
  readiness?: ReadinessState | undefined;
};
/**
 * Describes the message reallyme.platform.http.v1.HealthResponse.
 * Use `create(HealthResponseSchema)` to create a new message.
 */
export declare const HealthResponseSchema: GenMessage<HealthResponse>;
/**
 * @generated from message reallyme.platform.http.v1.WorkerHealthResponse
 */
export type WorkerHealthResponse = Message<'reallyme.platform.http.v1.WorkerHealthResponse'> & {
  /**
   * @generated from field: reallyme.platform.http.v1.HealthStatus status = 1;
   */
  status: HealthStatus;
};
/**
 * Describes the message reallyme.platform.http.v1.WorkerHealthResponse.
 * Use `create(WorkerHealthResponseSchema)` to create a new message.
 */
export declare const WorkerHealthResponseSchema: GenMessage<WorkerHealthResponse>;
/**
 * @generated from message reallyme.platform.http.v1.VersionResponse
 */
export type VersionResponse = Message<'reallyme.platform.http.v1.VersionResponse'> & {
  /**
   * @generated from field: optional string server_name = 1 [json_name = "server_name"];
   */
  serverName?: string | undefined;
  /**
   * @generated from field: optional string service_version = 2 [json_name = "service_version"];
   */
  serviceVersion?: string | undefined;
  /**
   * The HTTP contract always emits these fields, using null when unavailable.
   *
   * @generated from field: google.protobuf.Value git_sha = 3 [json_name = "git_sha"];
   */
  gitSha?: Value | undefined;
  /**
   * @generated from field: google.protobuf.Value build_timestamp = 4 [json_name = "build_timestamp"];
   */
  buildTimestamp?: Value | undefined;
  /**
   * @generated from field: google.protobuf.Value build_profile = 5 [json_name = "build_profile"];
   */
  buildProfile?: Value | undefined;
  /**
   * @generated from field: google.protobuf.Value rustc_version = 6 [json_name = "rustc_version"];
   */
  rustcVersion?: Value | undefined;
};
/**
 * Describes the message reallyme.platform.http.v1.VersionResponse.
 * Use `create(VersionResponseSchema)` to create a new message.
 */
export declare const VersionResponseSchema: GenMessage<VersionResponse>;
/**
 * The payload is an app-owned protobuf message identified by its full name.
 * This matches Connect's error-detail representation across HTTP and Worker hosts.
 *
 * @generated from message reallyme.platform.http.v1.ErrorDetail
 */
export type ErrorDetail = Message<'reallyme.platform.http.v1.ErrorDetail'> & {
  /**
   * @generated from field: string type = 1;
   */
  type: string;
  /**
   * @generated from field: bytes value = 2;
   */
  value: Uint8Array;
};
/**
 * Describes the message reallyme.platform.http.v1.ErrorDetail.
 * Use `create(ErrorDetailSchema)` to create a new message.
 */
export declare const ErrorDetailSchema: GenMessage<ErrorDetail>;
/**
 * @generated from message reallyme.platform.http.v1.HttpErrorBody
 */
export type HttpErrorBody = Message<'reallyme.platform.http.v1.HttpErrorBody'> & {
  /**
   * @generated from field: reallyme.platform.http.v1.HttpErrorCode code = 1;
   */
  code: HttpErrorCode;
  /**
   * @generated from field: string message = 2;
   */
  message: string;
  /**
   * @generated from field: optional string request_id = 3 [json_name = "request_id"];
   */
  requestId?: string | undefined;
  /**
   * @generated from field: repeated reallyme.platform.http.v1.ErrorDetail details = 4;
   */
  details: ErrorDetail[];
};
/**
 * Describes the message reallyme.platform.http.v1.HttpErrorBody.
 * Use `create(HttpErrorBodySchema)` to create a new message.
 */
export declare const HttpErrorBodySchema: GenMessage<HttpErrorBody>;
/**
 * @generated from message reallyme.platform.http.v1.HttpErrorEnvelope
 */
export type HttpErrorEnvelope = Message<'reallyme.platform.http.v1.HttpErrorEnvelope'> & {
  /**
   * @generated from field: reallyme.platform.http.v1.HttpErrorBody error = 1;
   */
  error?: HttpErrorBody | undefined;
};
/**
 * Describes the message reallyme.platform.http.v1.HttpErrorEnvelope.
 * Use `create(HttpErrorEnvelopeSchema)` to create a new message.
 */
export declare const HttpErrorEnvelopeSchema: GenMessage<HttpErrorEnvelope>;
/**
 * @generated from message reallyme.platform.http.v1.ConnectErrorBody
 */
export type ConnectErrorBody = Message<'reallyme.platform.http.v1.ConnectErrorBody'> & {
  /**
   * @generated from field: reallyme.platform.http.v1.ConnectErrorCode code = 1;
   */
  code: ConnectErrorCode;
  /**
   * @generated from field: string message = 2;
   */
  message: string;
  /**
   * @generated from field: repeated reallyme.platform.http.v1.ErrorDetail details = 3;
   */
  details: ErrorDetail[];
};
/**
 * Describes the message reallyme.platform.http.v1.ConnectErrorBody.
 * Use `create(ConnectErrorBodySchema)` to create a new message.
 */
export declare const ConnectErrorBodySchema: GenMessage<ConnectErrorBody>;
/**
 * @generated from message reallyme.platform.http.v1.RateLimitInspectionRequest
 */
export type RateLimitInspectionRequest =
  Message<'reallyme.platform.http.v1.RateLimitInspectionRequest'> & {
    /**
     * @generated from field: reallyme.platform.http.v1.RateLimitInspectionTransport transport = 1;
     */
    transport: RateLimitInspectionTransport;
    /**
     * @generated from field: string listener = 2;
     */
    listener: string;
    /**
     * @generated from field: string tier = 3;
     */
    tier: string;
  };
/**
 * Describes the message reallyme.platform.http.v1.RateLimitInspectionRequest.
 * Use `create(RateLimitInspectionRequestSchema)` to create a new message.
 */
export declare const RateLimitInspectionRequestSchema: GenMessage<RateLimitInspectionRequest>;
/**
 * @generated from message reallyme.platform.http.v1.RateLimitInspectionResponse
 */
export type RateLimitInspectionResponse =
  Message<'reallyme.platform.http.v1.RateLimitInspectionResponse'> & {
    /**
     * Presence preserves zero-valued counters in JSON responses.
     *
     * @generated from field: optional uint32 refill_tokens_per_second = 1 [json_name = "refill_tokens_per_second"];
     */
    refillTokensPerSecond?: number | undefined;
    /**
     * @generated from field: optional uint32 burst_tokens = 2 [json_name = "burst_tokens"];
     */
    burstTokens?: number | undefined;
    /**
     * @generated from field: optional uint32 configured_source_capacity = 3 [json_name = "configured_source_capacity"];
     */
    configuredSourceCapacity?: number | undefined;
    /**
     * @generated from field: optional uint32 effective_source_capacity = 4 [json_name = "effective_source_capacity"];
     */
    effectiveSourceCapacity?: number | undefined;
    /**
     * @generated from field: optional uint32 ipv6_source_prefix_len = 5 [json_name = "ipv6_source_prefix_len"];
     */
    ipv6SourcePrefixLen?: number | undefined;
    /**
     * @generated from field: reallyme.platform.http.v1.RateLimitInspectionScope scope = 6;
     */
    scope: RateLimitInspectionScope;
    /**
     * @generated from field: optional uint32 retained_buckets = 7 [json_name = "retained_buckets"];
     */
    retainedBuckets?: number | undefined;
    /**
     * @generated from field: optional uint32 overflow_buckets = 8 [json_name = "overflow_buckets"];
     */
    overflowBuckets?: number | undefined;
  };
/**
 * Describes the message reallyme.platform.http.v1.RateLimitInspectionResponse.
 * Use `create(RateLimitInspectionResponseSchema)` to create a new message.
 */
export declare const RateLimitInspectionResponseSchema: GenMessage<RateLimitInspectionResponse>;
/**
 * The lowercase enum values are the published JSON spellings.
 * Identifies which health surface produced the response.
 *
 * @generated from enum reallyme.platform.http.v1.HealthKind
 */
export declare enum HealthKind {
  /**
   * @generated from enum value: HEALTH_KIND_UNSPECIFIED = 0;
   */
  HEALTH_KIND_UNSPECIFIED = 0,
  /**
   * Process liveness probe.
   *
   * @generated from enum value: liveness = 1;
   */
  liveness = 1,
  /**
   * Traffic-readiness probe.
   *
   * @generated from enum value: readiness = 2;
   */
  readiness = 2,
}
/**
 * Describes the enum reallyme.platform.http.v1.HealthKind.
 */
export declare const HealthKindSchema: GenEnum<HealthKind>;
/**
 * Stable service health status used across transport mappings.
 *
 * @generated from enum reallyme.platform.http.v1.HealthStatus
 */
export declare enum HealthStatus {
  /**
   * @generated from enum value: HEALTH_STATUS_UNSPECIFIED = 0;
   */
  HEALTH_STATUS_UNSPECIFIED = 0,
  /**
   * The service should be treated as serving traffic.
   *
   * @generated from enum value: serving = 1;
   */
  serving = 1,
  /**
   * The service should be treated as not serving traffic.
   *
   * @generated from enum value: not_serving = 2;
   */
  not_serving = 2,
  /**
   * @generated from enum value: ok = 3;
   */
  ok = 3,
}
/**
 * Describes the enum reallyme.platform.http.v1.HealthStatus.
 */
export declare const HealthStatusSchema: GenEnum<HealthStatus>;
/**
 * Liveness state reported by the process.
 *
 * The foundational server kit keeps liveness intentionally simple: if the
 * process is still able to respond, it is live. Liveness must not depend on
 * downstream services or external systems because it answers whether the
 * process itself should be restarted.
 *
 * @generated from enum reallyme.platform.http.v1.LivenessState
 */
export declare enum LivenessState {
  /**
   * @generated from enum value: LIVENESS_STATE_UNSPECIFIED = 0;
   */
  LIVENESS_STATE_UNSPECIFIED = 0,
  /**
   * The process is live.
   *
   * @generated from enum value: live = 1;
   */
  live = 1,
}
/**
 * Describes the enum reallyme.platform.http.v1.LivenessState.
 */
export declare const LivenessStateSchema: GenEnum<LivenessState>;
/**
 * Typed readiness state used to decide whether a service should receive new
 * traffic.
 *
 * @generated from enum reallyme.platform.http.v1.ReadinessState
 */
export declare enum ReadinessState {
  /**
   * @generated from enum value: READINESS_STATE_UNSPECIFIED = 0;
   */
  READINESS_STATE_UNSPECIFIED = 0,
  /**
   * The service is ready to receive traffic.
   *
   * @generated from enum value: ready = 1;
   */
  ready = 1,
  /**
   * The service should not receive traffic.
   *
   * @generated from enum value: not_ready = 2;
   */
  not_ready = 2,
}
/**
 * Describes the enum reallyme.platform.http.v1.ReadinessState.
 */
export declare const ReadinessStateSchema: GenEnum<ReadinessState>;
/**
 * Stable error codes exposed by infrastructure endpoints.
 *
 * @generated from enum reallyme.platform.http.v1.HttpErrorCode
 */
export declare enum HttpErrorCode {
  /**
   * @generated from enum value: HTTP_ERROR_CODE_UNSPECIFIED = 0;
   */
  HTTP_ERROR_CODE_UNSPECIFIED = 0,
  /**
   * The request payload or parameters are invalid.
   *
   * @generated from enum value: bad_request = 1;
   */
  bad_request = 1,
  /**
   * Authentication is required or invalid.
   *
   * @generated from enum value: unauthorized = 2;
   */
  unauthorized = 2,
  /**
   * The caller is authenticated but not permitted.
   *
   * @generated from enum value: forbidden = 3;
   */
  forbidden = 3,
  /**
   * The requested resource does not exist.
   *
   * @generated from enum value: not_found = 4;
   */
  not_found = 4,
  /**
   * The HTTP method is not allowed for this route.
   *
   * @generated from enum value: method_not_allowed = 5;
   */
  method_not_allowed = 5,
  /**
   * The request conflicts with current resource state.
   *
   * @generated from enum value: conflict = 6;
   */
  conflict = 6,
  /**
   * The request requires a body length.
   *
   * @generated from enum value: length_required = 7;
   */
  length_required = 7,
  /**
   * The request body exceeds the configured limit.
   *
   * @generated from enum value: payload_too_large = 8;
   */
  payload_too_large = 8,
  /**
   * The request target exceeds the supported length.
   *
   * @generated from enum value: uri_too_long = 9;
   */
  uri_too_long = 9,
  /**
   * The request headers exceed configured limits.
   *
   * @generated from enum value: request_header_fields_too_large = 10;
   */
  request_header_fields_too_large = 10,
  /**
   * The request exceeded the configured timeout.
   *
   * @generated from enum value: request_timeout = 11;
   */
  request_timeout = 11,
  /**
   * The request exceeded a configured rate limit.
   *
   * @generated from enum value: too_many_requests = 12;
   */
  too_many_requests = 12,
  /**
   * The server is temporarily unable to accept more in-flight work.
   *
   * @generated from enum value: service_unavailable = 13;
   */
  service_unavailable = 13,
  /**
   * The caller sent an unsupported content type.
   *
   * @generated from enum value: unsupported_media_type = 14;
   */
  unsupported_media_type = 14,
  /**
   * The request content could not be processed.
   *
   * @generated from enum value: unprocessable_entity = 15;
   */
  unprocessable_entity = 15,
  /**
   * The requested protocol upgrade is unsupported.
   *
   * @generated from enum value: upgrade_required = 16;
   */
  upgrade_required = 16,
  /**
   * An unexpected server-side failure occurred.
   *
   * @generated from enum value: internal_server_error = 17;
   */
  internal_server_error = 17,
}
/**
 * Describes the enum reallyme.platform.http.v1.HttpErrorCode.
 */
export declare const HttpErrorCodeSchema: GenEnum<HttpErrorCode>;
/**
 * Connect defines a separate, unwrapped JSON error shape.
 *
 * @generated from enum reallyme.platform.http.v1.ConnectErrorCode
 */
export declare enum ConnectErrorCode {
  /**
   * @generated from enum value: CONNECT_ERROR_CODE_UNSPECIFIED = 0;
   */
  CONNECT_ERROR_CODE_UNSPECIFIED = 0,
  /**
   * @generated from enum value: invalid_argument = 1;
   */
  invalid_argument = 1,
  /**
   * @generated from enum value: permission_denied = 2;
   */
  permission_denied = 2,
  /**
   * @generated from enum value: resource_exhausted = 3;
   */
  resource_exhausted = 3,
  /**
   * @generated from enum value: deadline_exceeded = 4;
   */
  deadline_exceeded = 4,
  /**
   * @generated from enum value: internal = 5;
   */
  internal = 5,
}
/**
 * Describes the enum reallyme.platform.http.v1.ConnectErrorCode.
 */
export declare const ConnectErrorCodeSchema: GenEnum<ConnectErrorCode>;
/**
 * Lowercase values are the JSON spellings accepted by the loopback operator API.
 *
 * @generated from enum reallyme.platform.http.v1.RateLimitInspectionTransport
 */
export declare enum RateLimitInspectionTransport {
  /**
   * @generated from enum value: RATE_LIMIT_INSPECTION_TRANSPORT_UNSPECIFIED = 0;
   */
  RATE_LIMIT_INSPECTION_TRANSPORT_UNSPECIFIED = 0,
  /**
   * @generated from enum value: http = 1;
   */
  http = 1,
  /**
   * @generated from enum value: grpc = 2;
   */
  grpc = 2,
}
/**
 * Describes the enum reallyme.platform.http.v1.RateLimitInspectionTransport.
 */
export declare const RateLimitInspectionTransportSchema: GenEnum<RateLimitInspectionTransport>;
/**
 * @generated from enum reallyme.platform.http.v1.RateLimitInspectionScope
 */
export declare enum RateLimitInspectionScope {
  /**
   * @generated from enum value: RATE_LIMIT_INSPECTION_SCOPE_UNSPECIFIED = 0;
   */
  RATE_LIMIT_INSPECTION_SCOPE_UNSPECIFIED = 0,
  /**
   * @generated from enum value: per_source = 1;
   */
  per_source = 1,
  /**
   * @generated from enum value: shared = 2;
   */
  shared = 2,
}
/**
 * Describes the enum reallyme.platform.http.v1.RateLimitInspectionScope.
 */
export declare const RateLimitInspectionScopeSchema: GenEnum<RateLimitInspectionScope>;
