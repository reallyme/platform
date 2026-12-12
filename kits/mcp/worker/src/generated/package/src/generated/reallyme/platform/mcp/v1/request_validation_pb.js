// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0
import { enumDesc, fileDesc } from '@bufbuild/protobuf/codegenv2';
/**
 * Describes the file reallyme/platform/mcp/v1/request_validation.proto.
 */
export const file_reallyme_platform_mcp_v1_request_validation =
  /*@__PURE__*/
  fileDesc(
    'CjFyZWFsbHltZS9wbGF0Zm9ybS9tY3AvdjEvcmVxdWVzdF92YWxpZGF0aW9uLnByb3RvEhhyZWFsbHltZS5wbGF0Zm9ybS5tY3AudjEqqQIKEVJlcXVlc3RWYWxpZGF0aW9uEiIKHlJFUVVFU1RfVkFMSURBVElPTl9VTlNQRUNJRklFRBAAEh8KG1JFUVVFU1RfVkFMSURBVElPTl9BQ0NFUFRFRBABEiUKIVJFUVVFU1RfVkFMSURBVElPTl9NQUxGT1JNRURfSlNPThACEiYKIlJFUVVFU1RfVkFMSURBVElPTl9JTlZBTElEX1JFUVVFU1QQAxItCilSRVFVRVNUX1ZBTElEQVRJT05fSU5WQUxJRF9UT09MX0FSR1VNRU5UUxAEEiAKHFJFUVVFU1RfVkFMSURBVElPTl9UT09fTEFSR0UQBRIvCitSRVFVRVNUX1ZBTElEQVRJT05fSU5WQUxJRF9QUk9UT0NPTF9WRVJTSU9OEAZiBnByb3RvMw',
  );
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
