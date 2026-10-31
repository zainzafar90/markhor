import type { MathResult } from "./rich-math-engine.ts";
import { createWatchedWorker, type WatchedHandlers } from "../../workers/watched-worker-link.ts";
import type { MathRequest, MathResponse } from "./rich-math-protocol.ts";

/* failed: the engine crashed or hung; not cached */
export type MathOutcome = MathResult | { kind: "failed"; message: string };

export type MathHandlers = WatchedHandlers<MathResponse>;

export type MathLink = { send(request: MathRequest): void; terminate(): void };

export type MathClientOptions = {
  spawn(handlers: MathHandlers): MathLink;
  timeoutMs: number;
};

export type MathClient = {
  peek(tex: string, display: boolean): MathResult | undefined;
  render(tex: string, display: boolean): Promise<MathOutcome>;
};

const CACHE_ENTRIES = 2_000;

type Waiting = { key: string; settle(outcome: MathOutcome): void };

function keyOf(tex: string, display: boolean): string {
  return `${display ? "d" : "i"}${tex}`;
}

export function createMathClient(options: MathClientOptions): MathClient {
  const cache = new Map<string, MathResult>();
  const inflight = new Map<string, Promise<MathOutcome>>();
  const worker = createWatchedWorker<MathRequest, MathResponse, Waiting>({
    spawn: options.spawn,
    timeoutMs: options.timeoutMs,
    stallReason: "the math engine stopped answering",
    onAnswer(entry, response) {
      if ("failed" in response) {
        entry.settle({ kind: "failed", message: response.failed });
        return;
      }

      remember(entry.key, response.result);
      entry.settle(response.result);
    },
    onLost(lost, reason) {
      lost.forEach(({ entry }) => entry.settle({ kind: "failed", message: reason }));
    },
  });

  function remember(key: string, result: MathResult): void {
    cache.delete(key);
    cache.set(key, result);

    const oldest = cache.keys().next();

    if (cache.size > CACHE_ENTRIES && oldest.done !== true) {
      cache.delete(oldest.value);
    }
  }

  return {
    peek(tex, display) {
      return cache.get(keyOf(tex, display));
    },
    render(tex, display) {
      const key = keyOf(tex, display);
      const hit = cache.get(key);

      if (hit !== undefined) {
        return Promise.resolve(hit);
      }

      const shared = inflight.get(key);

      if (shared !== undefined) {
        return shared;
      }

      let finished = false;

      const pending = new Promise<MathOutcome>((resolve) => {
        const settle = (outcome: MathOutcome): void => {
          finished = true;
          inflight.delete(key);
          resolve(outcome);
        };

        try {
          worker.submit({ key, settle }, (id) => ({ id, tex, display }));
        } catch (error) {
          settle({
            kind: "failed",
            message: error instanceof Error ? error.message : String(error),
          });
        }
      });

      /* a start failure settles inside the executor */
      if (!finished) {
        inflight.set(key, pending);
      }

      return pending;
    },
  };
}
