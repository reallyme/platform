import { type McpEventStreamLimits } from './src/generated/worker_api.ts';
export declare function streamLimits(
  configured?: McpEventStreamLimits,
): McpEventStreamLimits | undefined;
/** Cancel only this exchange. The host may use the same session for a reconnect. */
export declare function guardEventStream(
  response: Response,
  signal: AbortSignal,
  limits: McpEventStreamLimits,
): Response;
