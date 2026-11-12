import { useEffect, useMemo, useState } from "react";

import { watchedPort } from "../../workers/watched-worker-port.ts";
import {
  createMarkdownClient,
  type MarkdownClient,
  type ParsedMarkdown,
} from "../parse/markdown-client.ts";
import { createTailLink } from "../incremental/markdown-tail-link.ts";
import { sameInput } from "../parse/markdown-cache.ts";
import type { ParseInput, ParseRequest, ParseResponse } from "../parse/markdown-protocol.ts";
import {
  createWorkerLink,
  type WorkerHandlers,
  type WorkerPort,
} from "../parse/markdown-worker-link.ts";
import { singleDollarFlag, useFlag } from "../rich/rich-flag-store.ts";

const WORKER_TIMEOUT_MS = 5_000;

const WORKER_ATTEMPTS = 2;

let shared: MarkdownClient | null = null;

function spawnParseWorker(handlers: WorkerHandlers): WorkerPort {
  const worker = new Worker(new URL("../parse/markdown-parse.worker.ts", import.meta.url), {
    type: "module",
  });

  return watchedPort<ParseRequest, ParseResponse>(worker, handlers, "markdown worker");
}

export function markdownClient(): MarkdownClient {
  shared ??= createMarkdownClient({
    link: createTailLink(
      createWorkerLink({
        spawn: spawnParseWorker,
        timeoutMs: WORKER_TIMEOUT_MS,
        maxAttempts: WORKER_ATTEMPTS,
        onIssue: (message) => console.warn(message),
      }),
    ),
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
  const singleDollar = useFlag(singleDollarFlag);
  const [parsed, setParsed] = useState<ParsedMarkdown | null>(null);
  const input = useMemo<ParseInput>(
    () => (singleDollar ? { text, streaming, singleDollar } : { text, streaming }),
    [text, streaming, singleDollar],
  );
  const current = parsed !== null && sameInput(parsed, input);
  const hit = current ? undefined : client.peek(input);

  useEffect(() => {
    client.render(slot, input, setParsed);
  }, [client, slot, input]);

  useEffect(() => () => client.release(slot), [client, slot]);

  return hit ? { ...input, doc: hit } : parsed;
}
