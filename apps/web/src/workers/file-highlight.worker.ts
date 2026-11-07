import type { HighlightRequest, HighlightResponse } from "../files/highlight-protocol.ts";
import { highlightLines } from "../markdown/code/markdown-highlight.ts";

self.addEventListener("message", (event: MessageEvent<HighlightRequest>) => {
  const { id, text, language } = event.data;
  const response: HighlightResponse = { id, lines: highlightLines(text, language) };

  self.postMessage(response, { transfer: [] });
});
