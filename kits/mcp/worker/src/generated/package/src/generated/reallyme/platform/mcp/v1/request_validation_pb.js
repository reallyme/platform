// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0
import { enumDesc, fileDesc, messageDesc } from '@bufbuild/protobuf/codegenv2';
import { file_google_protobuf_struct } from '@bufbuild/protobuf/wkt';
/**
 * Describes the file reallyme/platform/mcp/v1/request_validation.proto.
 */
export const file_reallyme_platform_mcp_v1_request_validation =
  /*@__PURE__*/
  fileDesc(
    'CjFyZWFsbHltZS9wbGF0Zm9ybS9tY3AvdjEvcmVxdWVzdF92YWxpZGF0aW9uLnByb3RvEhhyZWFsbHltZS5wbGF0Zm9ybS5tY3AudjEioAEKE1dvcmtlclJlcXVlc3RQb2xpY3kSHgoRbWF4X3JlcXVlc3RfYnl0ZXMYASABKA1IAIgBARIhChRib2R5X3JlYWRfdGltZW91dF9tcxgCIAEoDUgBiAEBEhcKD2FsbG93ZWRfb3JpZ2lucxgDIAMoCUIUChJfbWF4X3JlcXVlc3RfYnl0ZXNCFwoVX2JvZHlfcmVhZF90aW1lb3V0X21zIrgBChFXb3JrZXJScGNSZXNwb25zZRIPCgdqc29ucnBjGAEgASgJEiIKAmlkGAIgASgLMhYuZ29vZ2xlLnByb3RvYnVmLlZhbHVlEjkKBWVycm9yGAMgASgLMigucmVhbGx5bWUucGxhdGZvcm0ubWNwLnYxLldvcmtlclJwY0Vycm9ySAASKAoGcmVzdWx0GAQgASgLMhYuZ29vZ2xlLnByb3RvYnVmLlZhbHVlSABCCQoHb3V0Y29tZSIvCg5Xb3JrZXJScGNFcnJvchIMCgRjb2RlGAEgASgFEg8KB21lc3NhZ2UYAiABKAkiygEKC1JwY0VudmVsb3BlEg8KB2pzb25ycGMYASABKAkSIgoCaWQYAiABKAsyFi5nb29nbGUucHJvdG9idWYuVmFsdWUSDgoGbWV0aG9kGAMgASgJEicKBnBhcmFtcxgEIAEoCzIXLmdvb2dsZS5wcm90b2J1Zi5TdHJ1Y3QSJgoGcmVzdWx0GAUgASgLMhYuZ29vZ2xlLnByb3RvYnVmLlZhbHVlEiUKBWVycm9yGAYgASgLMhYuZ29vZ2xlLnByb3RvYnVmLlZhbHVlIkoKDlRvb2xQYXJhbWV0ZXJzEgwKBG5hbWUYASABKAkSKgoJYXJndW1lbnRzGAIgASgLMhcuZ29vZ2xlLnByb3RvYnVmLlN0cnVjdCIwChRJbml0aWFsaXplUGFyYW1ldGVycxIYChBwcm90b2NvbF92ZXJzaW9uGAEgASgJKqkCChFSZXF1ZXN0VmFsaWRhdGlvbhIiCh5SRVFVRVNUX1ZBTElEQVRJT05fVU5TUEVDSUZJRUQQABIfChtSRVFVRVNUX1ZBTElEQVRJT05fQUNDRVBURUQQARIlCiFSRVFVRVNUX1ZBTElEQVRJT05fTUFMRk9STUVEX0pTT04QAhImCiJSRVFVRVNUX1ZBTElEQVRJT05fSU5WQUxJRF9SRVFVRVNUEAMSLQopUkVRVUVTVF9WQUxJREFUSU9OX0lOVkFMSURfVE9PTF9BUkdVTUVOVFMQBBIgChxSRVFVRVNUX1ZBTElEQVRJT05fVE9PX0xBUkdFEAUSLworUkVRVUVTVF9WQUxJREFUSU9OX0lOVkFMSURfUFJPVE9DT0xfVkVSU0lPThAGYgZwcm90bzM',
    [file_google_protobuf_struct],
  );
/**
 * Describes the message reallyme.platform.mcp.v1.WorkerRequestPolicy.
 * Use `create(WorkerRequestPolicySchema)` to create a new message.
 */
export const WorkerRequestPolicySchema =
  /*@__PURE__*/
  messageDesc(file_reallyme_platform_mcp_v1_request_validation, 0);
/**
 * Describes the message reallyme.platform.mcp.v1.WorkerRpcResponse.
 * Use `create(WorkerRpcResponseSchema)` to create a new message.
 */
export const WorkerRpcResponseSchema =
  /*@__PURE__*/
  messageDesc(file_reallyme_platform_mcp_v1_request_validation, 1);
/**
 * Describes the message reallyme.platform.mcp.v1.WorkerRpcError.
 * Use `create(WorkerRpcErrorSchema)` to create a new message.
 */
export const WorkerRpcErrorSchema =
  /*@__PURE__*/
  messageDesc(file_reallyme_platform_mcp_v1_request_validation, 2);
/**
 * Describes the message reallyme.platform.mcp.v1.RpcEnvelope.
 * Use `create(RpcEnvelopeSchema)` to create a new message.
 */
export const RpcEnvelopeSchema =
  /*@__PURE__*/
  messageDesc(file_reallyme_platform_mcp_v1_request_validation, 3);
/**
 * Describes the message reallyme.platform.mcp.v1.ToolParameters.
 * Use `create(ToolParametersSchema)` to create a new message.
 */
export const ToolParametersSchema =
  /*@__PURE__*/
  messageDesc(file_reallyme_platform_mcp_v1_request_validation, 4);
/**
 * Describes the message reallyme.platform.mcp.v1.InitializeParameters.
 * Use `create(InitializeParametersSchema)` to create a new message.
 */
export const InitializeParametersSchema =
  /*@__PURE__*/
  messageDesc(file_reallyme_platform_mcp_v1_request_validation, 5);
/**
 * Results from the same raw request inspection on native and WebAssembly hosts.
 *
 * @generated from enum reallyme.platform.mcp.v1.RequestValidation
 */
export var RequestValidation;
(function (RequestValidation) {
  /**
   * @generated from enum value: REQUEST_VALIDATION_UNSPECIFIED = 0;
   */
  RequestValidation[(RequestValidation['UNSPECIFIED'] = 0)] = 'UNSPECIFIED';
  /**
   * @generated from enum value: REQUEST_VALIDATION_ACCEPTED = 1;
   */
  RequestValidation[(RequestValidation['ACCEPTED'] = 1)] = 'ACCEPTED';
  /**
   * @generated from enum value: REQUEST_VALIDATION_MALFORMED_JSON = 2;
   */
  RequestValidation[(RequestValidation['MALFORMED_JSON'] = 2)] = 'MALFORMED_JSON';
  /**
   * @generated from enum value: REQUEST_VALIDATION_INVALID_REQUEST = 3;
   */
  RequestValidation[(RequestValidation['INVALID_REQUEST'] = 3)] = 'INVALID_REQUEST';
  /**
   * The envelope has an unambiguous tool name and request ID, but its
   * arguments contain repeated members or are not a JSON object.
   *
   * @generated from enum value: REQUEST_VALIDATION_INVALID_TOOL_ARGUMENTS = 4;
   */
  RequestValidation[(RequestValidation['INVALID_TOOL_ARGUMENTS'] = 4)] = 'INVALID_TOOL_ARGUMENTS';
  /**
   * @generated from enum value: REQUEST_VALIDATION_TOO_LARGE = 5;
   */
  RequestValidation[(RequestValidation['TOO_LARGE'] = 5)] = 'TOO_LARGE';
  /**
   * @generated from enum value: REQUEST_VALIDATION_INVALID_PROTOCOL_VERSION = 6;
   */
  RequestValidation[(RequestValidation['INVALID_PROTOCOL_VERSION'] = 6)] =
    'INVALID_PROTOCOL_VERSION';
})(RequestValidation || (RequestValidation = {}));
/**
 * Describes the enum reallyme.platform.mcp.v1.RequestValidation.
 */
export const RequestValidationSchema =
  /*@__PURE__*/
  enumDesc(file_reallyme_platform_mcp_v1_request_validation, 0);
