import {
  createHighlightClient,
  type HighlightClient,
  type HighlightHandlers,
  type HighlightLink,
  type HighlightResponse,
} from "./project-search-highlight-client.ts";

const HIGHLIGHT_TIMEOUT_MS = 1_000;

function spawnHighlightWorker(handlers: HighlightHandlers): HighlightLink {
  const worker = new Worker(new URL("./project-search-highlight.worker.ts", import.meta.url), {
    type: "module",
  });

  worker.addEventListener("message", (event: MessageEvent<HighlightResponse>) => {
    handlers.onResponse(event.data);
  });
  worker.addEventListener("error", (event) => {
    event.preventDefault();
    console.warn("zenro: search highlight worker crashed", event.message);
    handlers.onCrash();
  });

  return {
    send: (request) => worker.postMessage(request, { transfer: [] }),
    terminate: () => worker.terminate(),
  };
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
