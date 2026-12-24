// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0
import { enumDesc, fileDesc, messageDesc } from '@bufbuild/protobuf/codegenv2';
import { file_google_protobuf_struct } from '@bufbuild/protobuf/wkt';
/**
 * Describes the file reallyme/platform/http/v1/http.proto.
 */
export const file_reallyme_platform_http_v1_http =
  /*@__PURE__*/
  fileDesc(
    'CiRyZWFsbHltZS9wbGF0Zm9ybS9odHRwL3YxL2h0dHAucHJvdG8SGXJlYWxseW1lLnBsYXRmb3JtLmh0dHAudjEinQIKDkhlYWx0aFJlc3BvbnNlEjMKBGtpbmQYASABKA4yJS5yZWFsbHltZS5wbGF0Zm9ybS5odHRwLnYxLkhlYWx0aEtpbmQSNwoGc3RhdHVzGAIgASgOMicucmVhbGx5bWUucGxhdGZvcm0uaHR0cC52MS5IZWFsdGhTdGF0dXMSPwoIbGl2ZW5lc3MYAyABKA4yKC5yZWFsbHltZS5wbGF0Zm9ybS5odHRwLnYxLkxpdmVuZXNzU3RhdGVIAIgBARJBCglyZWFkaW5lc3MYBCABKA4yKS5yZWFsbHltZS5wbGF0Zm9ybS5odHRwLnYxLlJlYWRpbmVzc1N0YXRlSAGIAQFCCwoJX2xpdmVuZXNzQgwKCl9yZWFkaW5lc3MiTwoUV29ya2VySGVhbHRoUmVzcG9uc2USNwoGc3RhdHVzGAEgASgOMicucmVhbGx5bWUucGxhdGZvcm0uaHR0cC52MS5IZWFsdGhTdGF0dXMi+wIKD1ZlcnNpb25SZXNwb25zZRIlCgtzZXJ2ZXJfbmFtZRgBIAEoCUgAUgtzZXJ2ZXJfbmFtZYgBARItCg9zZXJ2aWNlX3ZlcnNpb24YAiABKAlIAVIPc2VydmljZV92ZXJzaW9uiAEBEjAKB2dpdF9zaGEYAyABKAsyFi5nb29nbGUucHJvdG9idWYuVmFsdWVSB2dpdF9zaGESQAoPYnVpbGRfdGltZXN0YW1wGAQgASgLMhYuZ29vZ2xlLnByb3RvYnVmLlZhbHVlUg9idWlsZF90aW1lc3RhbXASPAoNYnVpbGRfcHJvZmlsZRgFIAEoCzIWLmdvb2dsZS5wcm90b2J1Zi5WYWx1ZVINYnVpbGRfcHJvZmlsZRI8Cg1ydXN0Y192ZXJzaW9uGAYgASgLMhYuZ29vZ2xlLnByb3RvYnVmLlZhbHVlUg1ydXN0Y192ZXJzaW9uQg4KDF9zZXJ2ZXJfbmFtZUISChBfc2VydmljZV92ZXJzaW9uIioKC0Vycm9yRGV0YWlsEgwKBHR5cGUYASABKAkSDQoFdmFsdWUYAiABKAwixQEKDUh0dHBFcnJvckJvZHkSNgoEY29kZRgBIAEoDjIoLnJlYWxseW1lLnBsYXRmb3JtLmh0dHAudjEuSHR0cEVycm9yQ29kZRIPCgdtZXNzYWdlGAIgASgJEiMKCnJlcXVlc3RfaWQYAyABKAlIAFIKcmVxdWVzdF9pZIgBARI3CgdkZXRhaWxzGAQgAygLMiYucmVhbGx5bWUucGxhdGZvcm0uaHR0cC52MS5FcnJvckRldGFpbEINCgtfcmVxdWVzdF9pZCJMChFIdHRwRXJyb3JFbnZlbG9wZRI3CgVlcnJvchgBIAEoCzIoLnJlYWxseW1lLnBsYXRmb3JtLmh0dHAudjEuSHR0cEVycm9yQm9keSKXAQoQQ29ubmVjdEVycm9yQm9keRI5CgRjb2RlGAEgASgOMisucmVhbGx5bWUucGxhdGZvcm0uaHR0cC52MS5Db25uZWN0RXJyb3JDb2RlEg8KB21lc3NhZ2UYAiABKAkSNwoHZGV0YWlscxgDIAMoCzImLnJlYWxseW1lLnBsYXRmb3JtLmh0dHAudjEuRXJyb3JEZXRhaWwiiAEKGlJhdGVMaW1pdEluc3BlY3Rpb25SZXF1ZXN0EkoKCXRyYW5zcG9ydBgBIAEoDjI3LnJlYWxseW1lLnBsYXRmb3JtLmh0dHAudjEuUmF0ZUxpbWl0SW5zcGVjdGlvblRyYW5zcG9ydBIQCghsaXN0ZW5lchgCIAEoCRIMCgR0aWVyGAMgASgJIqIFChtSYXRlTGltaXRJbnNwZWN0aW9uUmVzcG9uc2USPwoYcmVmaWxsX3Rva2Vuc19wZXJfc2Vjb25kGAEgASgNSABSGHJlZmlsbF90b2tlbnNfcGVyX3NlY29uZIgBARInCgxidXJzdF90b2tlbnMYAiABKA1IAVIMYnVyc3RfdG9rZW5ziAEBEkMKGmNvbmZpZ3VyZWRfc291cmNlX2NhcGFjaXR5GAMgASgNSAJSGmNvbmZpZ3VyZWRfc291cmNlX2NhcGFjaXR5iAEBEkEKGWVmZmVjdGl2ZV9zb3VyY2VfY2FwYWNpdHkYBCABKA1IA1IZZWZmZWN0aXZlX3NvdXJjZV9jYXBhY2l0eYgBARI7ChZpcHY2X3NvdXJjZV9wcmVmaXhfbGVuGAUgASgNSARSFmlwdjZfc291cmNlX3ByZWZpeF9sZW6IAQESQgoFc2NvcGUYBiABKA4yMy5yZWFsbHltZS5wbGF0Zm9ybS5odHRwLnYxLlJhdGVMaW1pdEluc3BlY3Rpb25TY29wZRIvChByZXRhaW5lZF9idWNrZXRzGAcgASgNSAVSEHJldGFpbmVkX2J1Y2tldHOIAQESLwoQb3ZlcmZsb3dfYnVja2V0cxgIIAEoDUgGUhBvdmVyZmxvd19idWNrZXRziAEBQhsKGV9yZWZpbGxfdG9rZW5zX3Blcl9zZWNvbmRCDwoNX2J1cnN0X3Rva2Vuc0IdChtfY29uZmlndXJlZF9zb3VyY2VfY2FwYWNpdHlCHAoaX2VmZmVjdGl2ZV9zb3VyY2VfY2FwYWNpdHlCGQoXX2lwdjZfc291cmNlX3ByZWZpeF9sZW5CEwoRX3JldGFpbmVkX2J1Y2tldHNCEwoRX292ZXJmbG93X2J1Y2tldHMqRgoKSGVhbHRoS2luZBIbChdIRUFMVEhfS0lORF9VTlNQRUNJRklFRBAAEgwKCGxpdmVuZXNzEAESDQoJcmVhZGluZXNzEAIqUwoMSGVhbHRoU3RhdHVzEh0KGUhFQUxUSF9TVEFUVVNfVU5TUEVDSUZJRUQQABILCgdzZXJ2aW5nEAESDwoLbm90X3NlcnZpbmcQAhIGCgJvaxADKjkKDUxpdmVuZXNzU3RhdGUSHgoaTElWRU5FU1NfU1RBVEVfVU5TUEVDSUZJRUQQABIICgRsaXZlEAEqSwoOUmVhZGluZXNzU3RhdGUSHwobUkVBRElORVNTX1NUQVRFX1VOU1BFQ0lGSUVEEAASCQoFcmVhZHkQARINCglub3RfcmVhZHkQAiqmAwoNSHR0cEVycm9yQ29kZRIfChtIVFRQX0VSUk9SX0NPREVfVU5TUEVDSUZJRUQQABIPCgtiYWRfcmVxdWVzdBABEhAKDHVuYXV0aG9yaXplZBACEg0KCWZvcmJpZGRlbhADEg0KCW5vdF9mb3VuZBAEEhYKEm1ldGhvZF9ub3RfYWxsb3dlZBAFEgwKCGNvbmZsaWN0EAYSEwoPbGVuZ3RoX3JlcXVpcmVkEAcSFQoRcGF5bG9hZF90b29fbGFyZ2UQCBIQCgx1cmlfdG9vX2xvbmcQCRIjCh9yZXF1ZXN0X2hlYWRlcl9maWVsZHNfdG9vX2xhcmdlEAoSEwoPcmVxdWVzdF90aW1lb3V0EAsSFQoRdG9vX21hbnlfcmVxdWVzdHMQDBIXChNzZXJ2aWNlX3VuYXZhaWxhYmxlEA0SGgoWdW5zdXBwb3J0ZWRfbWVkaWFfdHlwZRAOEhgKFHVucHJvY2Vzc2FibGVfZW50aXR5EA8SFAoQdXBncmFkZV9yZXF1aXJlZBAQEhkKFWludGVybmFsX3NlcnZlcl9lcnJvchARKqABChBDb25uZWN0RXJyb3JDb2RlEiIKHkNPTk5FQ1RfRVJST1JfQ09ERV9VTlNQRUNJRklFRBAAEhQKEGludmFsaWRfYXJndW1lbnQQARIVChFwZXJtaXNzaW9uX2RlbmllZBACEhYKEnJlc291cmNlX2V4aGF1c3RlZBADEhUKEWRlYWRsaW5lX2V4Y2VlZGVkEAQSDAoIaW50ZXJuYWwQBSpjChxSYXRlTGltaXRJbnNwZWN0aW9uVHJhbnNwb3J0Ei8KK1JBVEVfTElNSVRfSU5TUEVDVElPTl9UUkFOU1BPUlRfVU5TUEVDSUZJRUQQABIICgRodHRwEAESCAoEZ3JwYxACKmMKGFJhdGVMaW1pdEluc3BlY3Rpb25TY29wZRIrCidSQVRFX0xJTUlUX0lOU1BFQ1RJT05fU0NPUEVfVU5TUEVDSUZJRUQQABIOCgpwZXJfc291cmNlEAESCgoGc2hhcmVkEAJiBnByb3RvMw',
    [file_google_protobuf_struct],
  );
/**
 * Describes the message reallyme.platform.http.v1.HealthResponse.
 * Use `create(HealthResponseSchema)` to create a new message.
 */
export const HealthResponseSchema =
  /*@__PURE__*/
  messageDesc(file_reallyme_platform_http_v1_http, 0);
/**
 * Describes the message reallyme.platform.http.v1.WorkerHealthResponse.
 * Use `create(WorkerHealthResponseSchema)` to create a new message.
 */
export const WorkerHealthResponseSchema =
  /*@__PURE__*/
  messageDesc(file_reallyme_platform_http_v1_http, 1);
/**
 * Describes the message reallyme.platform.http.v1.VersionResponse.
 * Use `create(VersionResponseSchema)` to create a new message.
 */
export const VersionResponseSchema =
  /*@__PURE__*/
  messageDesc(file_reallyme_platform_http_v1_http, 2);
/**
 * Describes the message reallyme.platform.http.v1.ErrorDetail.
 * Use `create(ErrorDetailSchema)` to create a new message.
 */
export const ErrorDetailSchema =
  /*@__PURE__*/
  messageDesc(file_reallyme_platform_http_v1_http, 3);
/**
 * Describes the message reallyme.platform.http.v1.HttpErrorBody.
 * Use `create(HttpErrorBodySchema)` to create a new message.
 */
export const HttpErrorBodySchema =
  /*@__PURE__*/
  messageDesc(file_reallyme_platform_http_v1_http, 4);
/**
 * Describes the message reallyme.platform.http.v1.HttpErrorEnvelope.
 * Use `create(HttpErrorEnvelopeSchema)` to create a new message.
 */
export const HttpErrorEnvelopeSchema =
  /*@__PURE__*/
  messageDesc(file_reallyme_platform_http_v1_http, 5);
/**
 * Describes the message reallyme.platform.http.v1.ConnectErrorBody.
 * Use `create(ConnectErrorBodySchema)` to create a new message.
 */
export const ConnectErrorBodySchema =
  /*@__PURE__*/
  messageDesc(file_reallyme_platform_http_v1_http, 6);
/**
 * Describes the message reallyme.platform.http.v1.RateLimitInspectionRequest.
 * Use `create(RateLimitInspectionRequestSchema)` to create a new message.
 */
export const RateLimitInspectionRequestSchema =
  /*@__PURE__*/
  messageDesc(file_reallyme_platform_http_v1_http, 7);
/**
 * Describes the message reallyme.platform.http.v1.RateLimitInspectionResponse.
 * Use `create(RateLimitInspectionResponseSchema)` to create a new message.
 */
export const RateLimitInspectionResponseSchema =
  /*@__PURE__*/
  messageDesc(file_reallyme_platform_http_v1_http, 8);
/**
 * The lowercase enum values are the published JSON spellings.
 * Identifies which health surface produced the response.
 *
 * @generated from enum reallyme.platform.http.v1.HealthKind
 */
export var HealthKind;
(function (HealthKind) {
  /**
   * @generated from enum value: HEALTH_KIND_UNSPECIFIED = 0;
   */
  HealthKind[(HealthKind['HEALTH_KIND_UNSPECIFIED'] = 0)] = 'HEALTH_KIND_UNSPECIFIED';
  /**
   * Process liveness probe.
   *
   * @generated from enum value: liveness = 1;
   */
  HealthKind[(HealthKind['liveness'] = 1)] = 'liveness';
  /**
   * Traffic-readiness probe.
   *
   * @generated from enum value: readiness = 2;
   */
  HealthKind[(HealthKind['readiness'] = 2)] = 'readiness';
})(HealthKind || (HealthKind = {}));
/**
 * Describes the enum reallyme.platform.http.v1.HealthKind.
 */
export const HealthKindSchema =
  /*@__PURE__*/
  enumDesc(file_reallyme_platform_http_v1_http, 0);
/**
 * Stable service health status used across transport mappings.
 *
 * @generated from enum reallyme.platform.http.v1.HealthStatus
 */
export var HealthStatus;
(function (HealthStatus) {
  /**
   * @generated from enum value: HEALTH_STATUS_UNSPECIFIED = 0;
   */
  HealthStatus[(HealthStatus['HEALTH_STATUS_UNSPECIFIED'] = 0)] = 'HEALTH_STATUS_UNSPECIFIED';
  /**
   * The service should be treated as serving traffic.
   *
   * @generated from enum value: serving = 1;
   */
  HealthStatus[(HealthStatus['serving'] = 1)] = 'serving';
  /**
   * The service should be treated as not serving traffic.
   *
   * @generated from enum value: not_serving = 2;
   */
  HealthStatus[(HealthStatus['not_serving'] = 2)] = 'not_serving';
  /**
   * @generated from enum value: ok = 3;
   */
  HealthStatus[(HealthStatus['ok'] = 3)] = 'ok';
})(HealthStatus || (HealthStatus = {}));
/**
 * Describes the enum reallyme.platform.http.v1.HealthStatus.
 */
export const HealthStatusSchema =
  /*@__PURE__*/
  enumDesc(file_reallyme_platform_http_v1_http, 1);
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
export var LivenessState;
(function (LivenessState) {
  /**
   * @generated from enum value: LIVENESS_STATE_UNSPECIFIED = 0;
   */
  LivenessState[(LivenessState['LIVENESS_STATE_UNSPECIFIED'] = 0)] = 'LIVENESS_STATE_UNSPECIFIED';
  /**
   * The process is live.
   *
   * @generated from enum value: live = 1;
   */
  LivenessState[(LivenessState['live'] = 1)] = 'live';
})(LivenessState || (LivenessState = {}));
/**
 * Describes the enum reallyme.platform.http.v1.LivenessState.
 */
export const LivenessStateSchema =
  /*@__PURE__*/
  enumDesc(file_reallyme_platform_http_v1_http, 2);
/**
 * Typed readiness state used to decide whether a service should receive new
 * traffic.
 *
 * @generated from enum reallyme.platform.http.v1.ReadinessState
 */
export var ReadinessState;
(function (ReadinessState) {
  /**
   * @generated from enum value: READINESS_STATE_UNSPECIFIED = 0;
   */
  ReadinessState[(ReadinessState['READINESS_STATE_UNSPECIFIED'] = 0)] =
    'READINESS_STATE_UNSPECIFIED';
  /**
   * The service is ready to receive traffic.
   *
   * @generated from enum value: ready = 1;
   */
  ReadinessState[(ReadinessState['ready'] = 1)] = 'ready';
  /**
   * The service should not receive traffic.
   *
   * @generated from enum value: not_ready = 2;
   */
  ReadinessState[(ReadinessState['not_ready'] = 2)] = 'not_ready';
})(ReadinessState || (ReadinessState = {}));
/**
 * Describes the enum reallyme.platform.http.v1.ReadinessState.
 */
export const ReadinessStateSchema =
  /*@__PURE__*/
  enumDesc(file_reallyme_platform_http_v1_http, 3);
/**
 * Stable error codes exposed by infrastructure endpoints.
 *
 * @generated from enum reallyme.platform.http.v1.HttpErrorCode
 */
export var HttpErrorCode;
(function (HttpErrorCode) {
  /**
   * @generated from enum value: HTTP_ERROR_CODE_UNSPECIFIED = 0;
   */
  HttpErrorCode[(HttpErrorCode['HTTP_ERROR_CODE_UNSPECIFIED'] = 0)] = 'HTTP_ERROR_CODE_UNSPECIFIED';
  /**
   * The request payload or parameters are invalid.
   *
   * @generated from enum value: bad_request = 1;
   */
  HttpErrorCode[(HttpErrorCode['bad_request'] = 1)] = 'bad_request';
  /**
   * Authentication is required or invalid.
   *
   * @generated from enum value: unauthorized = 2;
   */
  HttpErrorCode[(HttpErrorCode['unauthorized'] = 2)] = 'unauthorized';
  /**
   * The caller is authenticated but not permitted.
   *
   * @generated from enum value: forbidden = 3;
   */
  HttpErrorCode[(HttpErrorCode['forbidden'] = 3)] = 'forbidden';
  /**
   * The requested resource does not exist.
   *
   * @generated from enum value: not_found = 4;
   */
  HttpErrorCode[(HttpErrorCode['not_found'] = 4)] = 'not_found';
  /**
   * The HTTP method is not allowed for this route.
   *
   * @generated from enum value: method_not_allowed = 5;
   */
  HttpErrorCode[(HttpErrorCode['method_not_allowed'] = 5)] = 'method_not_allowed';
  /**
   * The request conflicts with current resource state.
   *
   * @generated from enum value: conflict = 6;
   */
  HttpErrorCode[(HttpErrorCode['conflict'] = 6)] = 'conflict';
  /**
   * The request requires a body length.
   *
   * @generated from enum value: length_required = 7;
   */
  HttpErrorCode[(HttpErrorCode['length_required'] = 7)] = 'length_required';
  /**
   * The request body exceeds the configured limit.
   *
   * @generated from enum value: payload_too_large = 8;
   */
  HttpErrorCode[(HttpErrorCode['payload_too_large'] = 8)] = 'payload_too_large';
  /**
   * The request target exceeds the supported length.
   *
   * @generated from enum value: uri_too_long = 9;
   */
  HttpErrorCode[(HttpErrorCode['uri_too_long'] = 9)] = 'uri_too_long';
  /**
   * The request headers exceed configured limits.
   *
   * @generated from enum value: request_header_fields_too_large = 10;
   */
  HttpErrorCode[(HttpErrorCode['request_header_fields_too_large'] = 10)] =
    'request_header_fields_too_large';
  /**
   * The request exceeded the configured timeout.
   *
   * @generated from enum value: request_timeout = 11;
   */
  HttpErrorCode[(HttpErrorCode['request_timeout'] = 11)] = 'request_timeout';
  /**
   * The request exceeded a configured rate limit.
   *
   * @generated from enum value: too_many_requests = 12;
   */
  HttpErrorCode[(HttpErrorCode['too_many_requests'] = 12)] = 'too_many_requests';
  /**
   * The server is temporarily unable to accept more in-flight work.
   *
   * @generated from enum value: service_unavailable = 13;
   */
  HttpErrorCode[(HttpErrorCode['service_unavailable'] = 13)] = 'service_unavailable';
  /**
   * The caller sent an unsupported content type.
   *
   * @generated from enum value: unsupported_media_type = 14;
   */
  HttpErrorCode[(HttpErrorCode['unsupported_media_type'] = 14)] = 'unsupported_media_type';
  /**
   * The request content could not be processed.
   *
   * @generated from enum value: unprocessable_entity = 15;
   */
  HttpErrorCode[(HttpErrorCode['unprocessable_entity'] = 15)] = 'unprocessable_entity';
  /**
   * The requested protocol upgrade is unsupported.
   *
   * @generated from enum value: upgrade_required = 16;
   */
  HttpErrorCode[(HttpErrorCode['upgrade_required'] = 16)] = 'upgrade_required';
  /**
   * An unexpected server-side failure occurred.
   *
   * @generated from enum value: internal_server_error = 17;
   */
  HttpErrorCode[(HttpErrorCode['internal_server_error'] = 17)] = 'internal_server_error';
})(HttpErrorCode || (HttpErrorCode = {}));
/**
 * Describes the enum reallyme.platform.http.v1.HttpErrorCode.
 */
export const HttpErrorCodeSchema =
  /*@__PURE__*/
  enumDesc(file_reallyme_platform_http_v1_http, 4);
/**
 * Connect defines a separate, unwrapped JSON error shape.
 *
 * @generated from enum reallyme.platform.http.v1.ConnectErrorCode
 */
export var ConnectErrorCode;
(function (ConnectErrorCode) {
  /**
   * @generated from enum value: CONNECT_ERROR_CODE_UNSPECIFIED = 0;
   */
  ConnectErrorCode[(ConnectErrorCode['CONNECT_ERROR_CODE_UNSPECIFIED'] = 0)] =
    'CONNECT_ERROR_CODE_UNSPECIFIED';
  /**
   * @generated from enum value: invalid_argument = 1;
   */
  ConnectErrorCode[(ConnectErrorCode['invalid_argument'] = 1)] = 'invalid_argument';
  /**
   * @generated from enum value: permission_denied = 2;
   */
  ConnectErrorCode[(ConnectErrorCode['permission_denied'] = 2)] = 'permission_denied';
  /**
   * @generated from enum value: resource_exhausted = 3;
   */
  ConnectErrorCode[(ConnectErrorCode['resource_exhausted'] = 3)] = 'resource_exhausted';
  /**
   * @generated from enum value: deadline_exceeded = 4;
   */
  ConnectErrorCode[(ConnectErrorCode['deadline_exceeded'] = 4)] = 'deadline_exceeded';
  /**
   * @generated from enum value: internal = 5;
   */
  ConnectErrorCode[(ConnectErrorCode['internal'] = 5)] = 'internal';
})(ConnectErrorCode || (ConnectErrorCode = {}));
/**
 * Describes the enum reallyme.platform.http.v1.ConnectErrorCode.
 */
export const ConnectErrorCodeSchema =
  /*@__PURE__*/
  enumDesc(file_reallyme_platform_http_v1_http, 5);
/**
 * Lowercase values are the JSON spellings accepted by the loopback operator API.
 *
 * @generated from enum reallyme.platform.http.v1.RateLimitInspectionTransport
 */
export var RateLimitInspectionTransport;
(function (RateLimitInspectionTransport) {
  /**
   * @generated from enum value: RATE_LIMIT_INSPECTION_TRANSPORT_UNSPECIFIED = 0;
   */
  RateLimitInspectionTransport[
    (RateLimitInspectionTransport['RATE_LIMIT_INSPECTION_TRANSPORT_UNSPECIFIED'] = 0)
  ] = 'RATE_LIMIT_INSPECTION_TRANSPORT_UNSPECIFIED';
  /**
   * @generated from enum value: http = 1;
   */
  RateLimitInspectionTransport[(RateLimitInspectionTransport['http'] = 1)] = 'http';
  /**
   * @generated from enum value: grpc = 2;
   */
  RateLimitInspectionTransport[(RateLimitInspectionTransport['grpc'] = 2)] = 'grpc';
})(RateLimitInspectionTransport || (RateLimitInspectionTransport = {}));
/**
 * Describes the enum reallyme.platform.http.v1.RateLimitInspectionTransport.
 */
export const RateLimitInspectionTransportSchema =
  /*@__PURE__*/
  enumDesc(file_reallyme_platform_http_v1_http, 6);
/**
 * @generated from enum reallyme.platform.http.v1.RateLimitInspectionScope
 */
export var RateLimitInspectionScope;
(function (RateLimitInspectionScope) {
  /**
   * @generated from enum value: RATE_LIMIT_INSPECTION_SCOPE_UNSPECIFIED = 0;
   */
  RateLimitInspectionScope[
    (RateLimitInspectionScope['RATE_LIMIT_INSPECTION_SCOPE_UNSPECIFIED'] = 0)
  ] = 'RATE_LIMIT_INSPECTION_SCOPE_UNSPECIFIED';
  /**
   * @generated from enum value: per_source = 1;
   */
  RateLimitInspectionScope[(RateLimitInspectionScope['per_source'] = 1)] = 'per_source';
  /**
   * @generated from enum value: shared = 2;
   */
  RateLimitInspectionScope[(RateLimitInspectionScope['shared'] = 2)] = 'shared';
})(RateLimitInspectionScope || (RateLimitInspectionScope = {}));
/**
 * Describes the enum reallyme.platform.http.v1.RateLimitInspectionScope.
 */
export const RateLimitInspectionScopeSchema =
  /*@__PURE__*/
  enumDesc(file_reallyme_platform_http_v1_http, 7);
