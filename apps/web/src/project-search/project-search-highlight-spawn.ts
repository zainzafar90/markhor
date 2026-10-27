import { watchedPort } from "../workers/watched-worker-port.ts";
import {
  createHighlightClient,
  type HighlightClient,
  type HighlightHandlers,
  type HighlightLink,
  type HighlightRequest,
  type HighlightResponse,
} from "./project-search-highlight-client.ts";

const HIGHLIGHT_TIMEOUT_MS = 1_000;

function spawnHighlightWorker(handlers: HighlightHandlers): HighlightLink {
  const worker = new Worker(new URL("./project-search-highlight.worker.ts", import.meta.url), {
    type: "module",
  });

  return watchedPort<HighlightRequest, HighlightResponse>(
    worker,
    { onResponse: handlers.onResponse, onCrash: () => handlers.onCrash() },
    "search highlight worker",
  );
}

let shared: HighlightClient | null = null;

/* the worker starts with the first regex search */
export function highlightClient(): HighlightClient {
  shared ??= createHighlightClient({
    spawn: spawnHighlightWorker,
    timeoutMs: HIGHLIGHT_TIMEOUT_MS,
  });

  return shared;
}
