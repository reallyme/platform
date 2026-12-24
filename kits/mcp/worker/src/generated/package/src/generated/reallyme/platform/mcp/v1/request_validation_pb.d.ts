import type { GenEnum, GenFile, GenMessage } from '@bufbuild/protobuf/codegenv2';
import type { Value } from '@bufbuild/protobuf/wkt';
import type { JsonObject, Message } from '@bufbuild/protobuf';
/**
 * Describes the file reallyme/platform/mcp/v1/request_validation.proto.
 */
export declare const file_reallyme_platform_mcp_v1_request_validation: GenFile;
/**
 * Runtime-bound guards provide the native implementation separately. Only the
 * configurable request policy crosses the generated SDK boundary.
 *
 * @generated from message reallyme.platform.mcp.v1.WorkerRequestPolicy
 */
export type WorkerRequestPolicy = Message<'reallyme.platform.mcp.v1.WorkerRequestPolicy'> & {
  /**
   * @generated from field: optional uint32 max_request_bytes = 1;
   */
  maxRequestBytes?: number | undefined;
  /**
   * Whole-body deadline in the range 1 to 60000 ms, defaulting to 30000 ms.
   *
   * @generated from field: optional uint32 body_read_timeout_ms = 2;
   */
  bodyReadTimeoutMs?: number | undefined;
  /**
   * Exact HTTP(S) browser origins. Requests without Origin may proceed.
   *
   * @generated from field: repeated string allowed_origins = 3;
   */
  allowedOrigins: string[];
};
/**
 * Describes the message reallyme.platform.mcp.v1.WorkerRequestPolicy.
 * Use `create(WorkerRequestPolicySchema)` to create a new message.
 */
export declare const WorkerRequestPolicySchema: GenMessage<WorkerRequestPolicy>;
/**
 * Worker responses retain the protocol's string-or-number identifier and
 * exactly one outcome. The MCP SDK validates dynamic tool results separately.
 *
 * @generated from message reallyme.platform.mcp.v1.WorkerRpcResponse
 */
export type WorkerRpcResponse = Message<'reallyme.platform.mcp.v1.WorkerRpcResponse'> & {
  /**
   * @generated from field: string jsonrpc = 1;
   */
  jsonrpc: string;
  /**
   * @generated from field: google.protobuf.Value id = 2;
   */
  id?: Value | undefined;
  /**
   * @generated from oneof reallyme.platform.mcp.v1.WorkerRpcResponse.outcome
   */
  outcome:
    | {
        /**
         * @generated from field: reallyme.platform.mcp.v1.WorkerRpcError error = 3;
         */
        value: WorkerRpcError;
        case: 'error';
      }
    | {
        /**
         * @generated from field: google.protobuf.Value result = 4;
         */
        value: Value;
        case: 'result';
      }
    | {
        case: undefined;
        value?: undefined;
      };
};
/**
 * Describes the message reallyme.platform.mcp.v1.WorkerRpcResponse.
 * Use `create(WorkerRpcResponseSchema)` to create a new message.
 */
export declare const WorkerRpcResponseSchema: GenMessage<WorkerRpcResponse>;
/**
 * @generated from message reallyme.platform.mcp.v1.WorkerRpcError
 */
export type WorkerRpcError = Message<'reallyme.platform.mcp.v1.WorkerRpcError'> & {
  /**
   * @generated from field: int32 code = 1;
   */
  code: number;
  /**
   * @generated from field: string message = 2;
   */
  message: string;
};
/**
 * Describes the message reallyme.platform.mcp.v1.WorkerRpcError.
 * Use `create(WorkerRpcErrorSchema)` to create a new message.
 */
export declare const WorkerRpcErrorSchema: GenMessage<WorkerRpcError>;
/**
 * The inspector projects only routing fields and keeps their original JSON
 * tokens. Explicit null must remain distinguishable from a missing member.
 *
 * @generated from message reallyme.platform.mcp.v1.RpcEnvelope
 */
export type RpcEnvelope = Message<'reallyme.platform.mcp.v1.RpcEnvelope'> & {
  /**
   * @generated from field: string jsonrpc = 1;
   */
  jsonrpc: string;
  /**
   * @generated from field: google.protobuf.Value id = 2;
   */
  id?: Value | undefined;
  /**
   * @generated from field: string method = 3;
   */
  method: string;
  /**
   * @generated from field: google.protobuf.Struct params = 4;
   */
  params?: JsonObject | undefined;
  /**
   * @generated from field: google.protobuf.Value result = 5;
   */
  result?: Value | undefined;
  /**
   * @generated from field: google.protobuf.Value error = 6;
   */
  error?: Value | undefined;
};
/**
 * Describes the message reallyme.platform.mcp.v1.RpcEnvelope.
 * Use `create(RpcEnvelopeSchema)` to create a new message.
 */
export declare const RpcEnvelopeSchema: GenMessage<RpcEnvelope>;
/**
 * @generated from message reallyme.platform.mcp.v1.ToolParameters
 */
export type ToolParameters = Message<'reallyme.platform.mcp.v1.ToolParameters'> & {
  /**
   * @generated from field: string name = 1;
   */
  name: string;
  /**
   * @generated from field: google.protobuf.Struct arguments = 2;
   */
  arguments?: JsonObject | undefined;
};
/**
 * Describes the message reallyme.platform.mcp.v1.ToolParameters.
 * Use `create(ToolParametersSchema)` to create a new message.
 */
export declare const ToolParametersSchema: GenMessage<ToolParameters>;
/**
 * @generated from message reallyme.platform.mcp.v1.InitializeParameters
 */
export type InitializeParameters = Message<'reallyme.platform.mcp.v1.InitializeParameters'> & {
  /**
   * @generated from field: string protocol_version = 1;
   */
  protocolVersion: string;
};
/**
 * Describes the message reallyme.platform.mcp.v1.InitializeParameters.
 * Use `create(InitializeParametersSchema)` to create a new message.
 */
export declare const InitializeParametersSchema: GenMessage<InitializeParameters>;
/**
 * Results from the same raw request inspection on native and WebAssembly hosts.
 *
 * @generated from enum reallyme.platform.mcp.v1.RequestValidation
 */
export declare enum RequestValidation {
  /**
   * @generated from enum value: REQUEST_VALIDATION_UNSPECIFIED = 0;
   */
  UNSPECIFIED = 0,
  /**
   * @generated from enum value: REQUEST_VALIDATION_ACCEPTED = 1;
   */
  ACCEPTED = 1,
  /**
   * @generated from enum value: REQUEST_VALIDATION_MALFORMED_JSON = 2;
   */
  MALFORMED_JSON = 2,
  /**
   * @generated from enum value: REQUEST_VALIDATION_INVALID_REQUEST = 3;
   */
  INVALID_REQUEST = 3,
  /**
   * The envelope has an unambiguous tool name and request ID, but its
   * arguments contain repeated members or are not a JSON object.
   *
   * @generated from enum value: REQUEST_VALIDATION_INVALID_TOOL_ARGUMENTS = 4;
   */
  INVALID_TOOL_ARGUMENTS = 4,
  /**
   * @generated from enum value: REQUEST_VALIDATION_TOO_LARGE = 5;
   */
  TOO_LARGE = 5,
  /**
   * @generated from enum value: REQUEST_VALIDATION_INVALID_PROTOCOL_VERSION = 6;
   */
  INVALID_PROTOCOL_VERSION = 6,
}
/**
 * Describes the enum reallyme.platform.mcp.v1.RequestValidation.
 */
export declare const RequestValidationSchema: GenEnum<RequestValidation>;
