import { splitMatches } from "./project-search-highlight.ts";
import type { HighlightRequest, HighlightResponse } from "./project-search-highlight-client.ts";

self.addEventListener("message", (event: MessageEvent<HighlightRequest>) => {
  const { id, text, query } = event.data;
  const response: HighlightResponse = { id, spans: splitMatches(text, query) };

  self.postMessage(response, { transfer: [] });
});
