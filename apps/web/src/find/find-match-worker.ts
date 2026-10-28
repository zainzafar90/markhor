import { matchSpans } from "./find-match.ts";
import type { MatchRequest } from "./find-match-queue.ts";

self.addEventListener("message", (event: MessageEvent<MatchRequest>): void => {
  const { id, text, source } = event.data;
  const spans = matchSpans(text, new RegExp(source, "giu"));

  self.postMessage({ id, spans }, { transfer: [] });
});
