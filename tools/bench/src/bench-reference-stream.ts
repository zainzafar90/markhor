import type { MarkhorServer } from "./bench-server.ts";

type Chunk = { at: number; bytes: number };

/* an always-online SSE reader; sizes what a client missed */
export type ReferenceStream = {
  bytesBetween(from: number, to: number): number;
  stop(): void;
};

export function openReferenceStream(server: MarkhorServer, after: number): ReferenceStream {
  const controller = new AbortController();
  const chunks: Chunk[] = [];

  const read = async (): Promise<void> => {
    const response = await fetch(`${server.origin}/v1/events?after=${after}`, {
      headers: { Authorization: `Bearer ${server.token}`, Accept: "text/event-stream" },
      signal: controller.signal,
    });

    if (!response.ok || !response.body) {
      throw new Error(`reference stream: HTTP ${response.status}`);
    }

    for await (const chunk of response.body) {
      chunks.push({ at: Date.now(), bytes: chunk.byteLength });
    }
  };

  read().catch((error: unknown) => {
    if (!controller.signal.aborted) {
      console.error("bench: reference stream failed", error);
    }
  });

  return {
    bytesBetween(from, to) {
      return chunks
        .filter((chunk) => chunk.at >= from && chunk.at <= to)
        .reduce((sum, chunk) => sum + chunk.bytes, 0);
    },
    stop: () => controller.abort(),
  };
}
