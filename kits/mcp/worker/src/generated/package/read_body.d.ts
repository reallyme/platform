export type BodyRead =
  | Readonly<{
      status: 'read';
      length: number;
    }>
  | Readonly<{
      status: 'size' | 'frames' | 'timeout' | 'json';
    }>;
export declare function readBody(
  stream: ReadableStream<Uint8Array> | null,
  bytes: Uint8Array,
  timeoutMs: number,
): Promise<BodyRead>;
