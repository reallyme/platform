import type { GenFile, GenMessage } from '@bufbuild/protobuf/codegenv2';
import type { Value } from '@bufbuild/protobuf/wkt';
import type { Message } from '@bufbuild/protobuf';
/**
 * Describes the file reallyme/platform/mcp/v1/oauth.proto.
 */
export declare const file_reallyme_platform_mcp_v1_oauth: GenFile;
/**
 * The OAuth adapter encodes these names as an RFC 7662 form.
 *
 * @generated from message reallyme.platform.mcp.v1.TokenIntrospectionRequest
 */
export type TokenIntrospectionRequest =
  Message<'reallyme.platform.mcp.v1.TokenIntrospectionRequest'> & {
    /**
     * @generated from field: string token = 1;
     */
    token: string;
    /**
     * @generated from field: string token_type_hint = 2 [json_name = "token_type_hint"];
     */
    tokenTypeHint: string;
    /**
     * @generated from field: string client_id = 3 [json_name = "client_id"];
     */
    clientId: string;
    /**
     * @generated from field: string client_secret = 4 [json_name = "client_secret"];
     */
    clientSecret: string;
  };
/**
 * Describes the message reallyme.platform.mcp.v1.TokenIntrospectionRequest.
 * Use `create(TokenIntrospectionRequestSchema)` to create a new message.
 */
export declare const TokenIntrospectionRequestSchema: GenMessage<TokenIntrospectionRequest>;
/**
 * The introspection adapter projects RFC 7662 responses onto the fields the
 * resource gate uses. The issuer may return additional registered claims.
 *
 * @generated from message reallyme.platform.mcp.v1.TokenIntrospection
 */
export type TokenIntrospection = Message<'reallyme.platform.mcp.v1.TokenIntrospection'> & {
  /**
   * @generated from field: optional bool active = 1;
   */
  active?: boolean | undefined;
  /**
   * @generated from field: optional string token_type = 2 [json_name = "token_type"];
   */
  tokenType?: string | undefined;
  /**
   * @generated from field: optional string scope = 3;
   */
  scope?: string | undefined;
  /**
   * @generated from field: optional string sub = 4;
   */
  sub?: string | undefined;
  /**
   * OAuth issuers may return a single audience string or a JSON string array.
   *
   * @generated from field: google.protobuf.Value aud = 5;
   */
  aud?: Value | undefined;
  /**
   * @generated from field: google.protobuf.Value cnf = 6;
   */
  cnf?: Value | undefined;
};
/**
 * Describes the message reallyme.platform.mcp.v1.TokenIntrospection.
 * Use `create(TokenIntrospectionSchema)` to create a new message.
 */
export declare const TokenIntrospectionSchema: GenMessage<TokenIntrospection>;
/**
 * RFC 9728 resource metadata is serialized using the standard JSON field names.
 *
 * @generated from message reallyme.platform.mcp.v1.ProtectedResourceMetadata
 */
export type ProtectedResourceMetadata =
  Message<'reallyme.platform.mcp.v1.ProtectedResourceMetadata'> & {
    /**
     * @generated from field: string resource = 1;
     */
    resource: string;
    /**
     * @generated from field: repeated string authorization_servers = 2 [json_name = "authorization_servers"];
     */
    authorizationServers: string[];
    /**
     * @generated from field: repeated string scopes_supported = 3 [json_name = "scopes_supported"];
     */
    scopesSupported: string[];
    /**
     * @generated from field: repeated string bearer_methods_supported = 4 [json_name = "bearer_methods_supported"];
     */
    bearerMethodsSupported: string[];
  };
/**
 * Describes the message reallyme.platform.mcp.v1.ProtectedResourceMetadata.
 * Use `create(ProtectedResourceMetadataSchema)` to create a new message.
 */
export declare const ProtectedResourceMetadataSchema: GenMessage<ProtectedResourceMetadata>;
