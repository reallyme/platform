import type { GenEnum, GenFile } from '@bufbuild/protobuf/codegenv2';
/**
 * Describes the file reallyme/platform/mcp/v1/request_validation.proto.
 */
export declare const file_reallyme_platform_mcp_v1_request_validation: GenFile;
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
