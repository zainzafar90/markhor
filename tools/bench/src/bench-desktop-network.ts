import { createConnection, createServer, type Socket } from "node:net";

import { call, journalHead } from "./bench-api.ts";
import type { MarkhorServer } from "./bench-server.ts";

const EVENT_TIMEOUT_MS = 30_000;

type Pair = { client: Socket; upstream: Socket; frozen: boolean };

/* sleep: old sockets go silent, reset when used */
export type SleepProxy = { origin: string; sleep(): void; close(): void };

export async function startSleepProxy(target: MarkhorServer): Promise<SleepProxy> {
  const port = Number(new URL(target.origin).port);
  const pairs = new Set<Pair>();
  const server = createServer((client) => {
    const upstream = createConnection({ host: "127.0.0.1", port });
    const pair: Pair = { client, upstream, frozen: false };

    client.on("data", (chunk) => {
      if (pair.frozen) {
        upstream.destroy();
        client.resetAndDestroy();
        return;
      }

      upstream.write(chunk);
    });
    upstream.on("data", (chunk) => {
      if (!pair.frozen) {
        client.write(chunk);
      }
    });
    client.on("close", () => upstream.destroy());
    upstream.on("close", () => client.destroy());
    client.on("error", () => upstream.destroy());
    upstream.on("error", () => client.destroy());
    pairs.add(pair);
  });

  await new Promise<void>((resolve, reject) => {
    server.once("error", reject);
    server.listen(0, "127.0.0.1", () => resolve());
  });

  const address = server.address();

  if (address === null || typeof address === "string") {
    throw new Error("sleep proxy has no TCP address");
  }

  return {
    origin: `http://127.0.0.1:${address.port}`,
    sleep() {
      pairs.forEach((pair) => {
        pair.frozen = true;
      });
    },
    close() {
      pairs.forEach((pair) => pair.client.destroy());
      server.close();
    },
  };
}

export type SeenEvent = { at: number; data: Record<string, unknown> };

function eventOf(line: string, type: string): SeenEvent | null {
  const parsed: unknown = JSON.parse(line.slice("data:".length));

  if (typeof parsed !== "object" || parsed === null || !("type" in parsed)) {
    throw new Error(`event without a type: ${line.slice(0, 200)}`);
  }

  if (parsed.type !== type) {
    return null;
  }

  const data = "data" in parsed ? parsed.data : null;

  if (typeof data !== "object" || data === null) {
    throw new Error(`${type} without data: ${line.slice(0, 200)}`);
  }

  return { at: Date.now(), data: { ...data } };
}

/* the first event of type after now */
export async function waitForEvent(server: MarkhorServer, type: string): Promise<SeenEvent> {
  const response = await fetch(`${server.origin}/v1/events?after=${await journalHead(server)}`, {
    headers: { Authorization: `Bearer ${server.token}`, Accept: "text/event-stream" },
    signal: AbortSignal.timeout(EVENT_TIMEOUT_MS),
  });

  if (!response.ok || !response.body) {
    throw new Error(`event stream: HTTP ${response.status}`);
  }

  const decoder = new TextDecoder();
  let buffer = "";

  for await (const chunk of response.body) {
    buffer += decoder.decode(chunk, { stream: true });

    const lines = buffer.split("\n");

    buffer = lines.pop() ?? "";

    for (const line of lines.filter((text) => text.startsWith("data:"))) {
      const seen = eventOf(line, type);

      if (seen !== null) {
        return seen;
      }
    }
  }

  throw new Error(`event stream ended before ${type}`);
}

export async function allowApproval(server: MarkhorServer, approvalId: string): Promise<void> {
  await call(server, "POST", `/v1/approvals/${approvalId}/decision`, { decision: "allow" });
}
