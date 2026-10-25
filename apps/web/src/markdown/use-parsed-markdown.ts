import { useEffect, useState } from "react";

import {
  createMarkdownClient,
  type MarkdownClient,
  type ParsedMarkdown,
} from "./markdown-client.ts";
import type { ParseResponse } from "./markdown-protocol.ts";
import { createWorkerLink, type WorkerHandlers, type WorkerPort } from "./markdown-worker-link.ts";

const WORKER_TIMEOUT_MS = 5_000;

const WORKER_ATTEMPTS = 2;

let shared: MarkdownClient | null = null;

function spawnParseWorker(handlers: WorkerHandlers): WorkerPort {
  const worker = new Worker(new URL("./markdown-parse.worker.ts", import.meta.url), {
    type: "module",
  });

  worker.addEventListener("message", (event: MessageEvent<ParseResponse>) => {
    handlers.onResponse(event.data);
  });
  worker.addEventListener("error", (event) => {
    event.preventDefault();
    handlers.onCrash(event.message || "worker error");
  });
  worker.addEventListener("messageerror", () => handlers.onCrash("unreadable worker message"));

  return {
    post: (request) => worker.postMessage(request, { transfer: [] }),
    terminate: () => worker.terminate(),
  };
}

function markdownClient(): MarkdownClient {
  shared ??= createMarkdownClient({
    link: createWorkerLink({
      spawn: spawnParseWorker,
      timeoutMs: WORKER_TIMEOUT_MS,
      maxAttempts: WORKER_ATTEMPTS,
      onIssue: (message) => console.warn(message),
    }),
  });

  return shared;
}

/* null until a tree for a prefix arrives */
export function useParsedMarkdown(
  slot: string,
  text: string,
  streaming: boolean,
): ParsedMarkdown | null {
  const client = markdownClient();
  const [parsed, setParsed] = useState<ParsedMarkdown | null>(null);
  const current = parsed?.text === text && parsed.streaming === streaming;
  const hit = current ? undefined : client.peek({ text, streaming });

  useEffect(() => {
    client.render(slot, { text, streaming }, setParsed);
  }, [client, slot, text, streaming]);

  useEffect(() => () => client.release(slot), [client, slot]);

  return hit ? { doc: hit, text, streaming } : parsed;
}
