import type { MarkhorServer } from "./markhor-client.ts";
import { parseMarkhorEvent, type MarkhorEvent } from "./markhor-event.ts";

const RECONNECT_DELAY_MS = 1_000;
const MAX_RECONNECTS = 20;

export class ResyncRequired extends Error {}

type Frame = { event: string | null; data: string[] };

/* one SSE frame per blank line */
export function parseFrames(buffer: string): { frames: Frame[]; rest: string } {
  const frames: Frame[] = [];
  const blocks = buffer.split(/\r?\n\r?\n/);
  const rest = blocks.pop() ?? "";

  for (const block of blocks) {
    const frame: Frame = { event: null, data: [] };

    for (const line of block.split(/\r?\n/)) {
      if (line.startsWith("data:")) {
        frame.data.push(line.slice(5).replace(/^ /, ""));
      } else if (line.startsWith("event:")) {
        frame.event = line.slice(6).trim();
      }
    }

    frames.push(frame);
  }

  return { frames, rest };
}

async function* readOnce(
  server: MarkhorServer,
  after: number,
  signal: AbortSignal,
): AsyncGenerator<MarkhorEvent> {
  const response = await fetch(`${server.origin}/v1/events?after=${after}`, {
    headers: { Authorization: `Bearer ${server.token}`, Accept: "text/event-stream" },
    signal,
  });

  if (!response.ok || response.body === null) {
    throw new Error(
      `GET /v1/events: HTTP ${response.status}: ${(await response.text()).slice(0, 300)}`,
    );
  }

  const decoder = new TextDecoder();
  let buffer = "";

  for await (const chunk of response.body) {
    buffer += decoder.decode(chunk, { stream: true });

    const parsed = parseFrames(buffer);

    buffer = parsed.rest;

    for (const frame of parsed.frames) {
      if (frame.event === "resync_required") {
        throw new ResyncRequired(`event stream needs a resync: ${frame.data.join("\n")}`);
      }

      if (frame.data.length > 0) {
        yield parseMarkhorEvent(JSON.parse(frame.data.join("\n")), "event stream");
      }
    }
  }
}

/* reconnects from the last seq; never ends on its own */
export async function* streamEvents(
  server: MarkhorServer,
  after: number,
  signal: AbortSignal,
): AsyncGenerator<MarkhorEvent> {
  let last = after;
  let failures = 0;

  while (!signal.aborted) {
    try {
      for await (const event of readOnce(server, last, signal)) {
        failures = 0;
        last = event.seq;
        yield event;
      }
    } catch (error) {
      if (signal.aborted || error instanceof ResyncRequired) {
        throw error;
      }

      failures += 1;

      if (failures > MAX_RECONNECTS) {
        throw new Error(`event stream failed ${failures} times in a row`, { cause: error });
      }

      console.warn(`agent-bench: event stream dropped after seq ${last}: ${String(error)}`);
    }

    await new Promise((resolve) => setTimeout(resolve, RECONNECT_DELAY_MS));
  }
}
