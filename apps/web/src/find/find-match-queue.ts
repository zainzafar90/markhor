import type { MatchSpan } from "./find-match.ts";

export type MatchRequest = { id: number; text: string; source: string };

export type MatchReply = { id: number; spans: MatchSpan[] };

export function createMatchQueue(send: (request: MatchRequest) => void): {
  request(text: string, pattern: RegExp, ready: (spans: MatchSpan[]) => void): void;
  receive(reply: MatchReply): void;
} {
  let id = 0;
  const pending = new Map<number, (spans: MatchSpan[]) => void>();

  return {
    request(text, pattern, ready) {
      id += 1;
      pending.set(id, ready);
      send({ id, text, source: pattern.source });
    },
    receive({ id: completed, spans }) {
      const ready = pending.get(completed);

      pending.delete(completed);
      ready?.(spans);
    },
  };
}

/* off the main thread; started by the first long row */
export function startMatchWorker(onReply: (reply: MatchReply) => void): Worker {
  const worker = new Worker(new URL("./find-match-worker.ts", import.meta.url), {
    type: "module",
  });

  worker.addEventListener("message", (event: MessageEvent<MatchReply>) => onReply(event.data));

  return worker;
}
