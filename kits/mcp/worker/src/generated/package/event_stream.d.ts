/** Positive whole milliseconds, each bounded to one day. */
export interface McpEventStreamLimits {
  /** Absolute response lifetime. Defaults to ten minutes. */
  readonly lifetimeMs: number;
  /** Maximum wait for bytes while the reader has demand. Defaults to two minutes. */
  readonly idleMs: number;
  /** Maximum time without downstream demand. Defaults to thirty seconds. */
  readonly stallMs: number;
}
export declare function streamLimits(
  configured?: McpEventStreamLimits,
): McpEventStreamLimits | undefined;
/** Cancel only this exchange. The host may use the same session for a reconnect. */
export declare function guardEventStream(
  response: Response,
  signal: AbortSignal,
  limits: McpEventStreamLimits,
): Response;
