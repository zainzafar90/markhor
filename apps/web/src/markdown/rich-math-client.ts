import type { MathResult } from "./rich-math-engine.ts";
import type { MathRequest, MathResponse } from "./rich-math-protocol.ts";

/* failed: the engine crashed or hung; not cached */
export type MathOutcome = MathResult | { kind: "failed"; message: string };

export type MathHandlers = {
  onResponse(response: MathResponse): void;
  onCrash(reason: string): void;
};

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

/* one worker, restarted after a crash or a silent stretch */
export function createMathClient(options: MathClientOptions): MathClient {
  const cache = new Map<string, MathResult>();
  const inflight = new Map<string, Promise<MathOutcome>>();
  const waiting = new Map<number, Waiting>();
  let link: MathLink | null = null;
  let watchdog: ReturnType<typeof setTimeout> | null = null;
  let nextId = 1;

  function arm(): void {
    if (watchdog !== null) {
      clearTimeout(watchdog);
      watchdog = null;
    }

    if (waiting.size > 0) {
      watchdog = setTimeout(() => crash("the math engine stopped answering"), options.timeoutMs);
    }
  }

  function crash(reason: string): void {
    link?.terminate();
    link = null;

    const lost = [...waiting.values()];

    waiting.clear();
    arm();
    lost.forEach((entry) => entry.settle({ kind: "failed", message: reason }));
  }

  function remember(key: string, result: MathResult): void {
    cache.delete(key);
    cache.set(key, result);

    const oldest = cache.keys().next();

    if (cache.size > CACHE_ENTRIES && oldest.done !== true) {
      cache.delete(oldest.value);
    }
  }

  function onResponse(response: MathResponse): void {
    const entry = waiting.get(response.id);

    if (entry === undefined) {
      return;
    }

    waiting.delete(response.id);
    arm();

    if ("failed" in response) {
      entry.settle({ kind: "failed", message: response.failed });
      return;
    }

    remember(entry.key, response.result);
    entry.settle(response.result);
  }

  function connection(): MathLink {
    link ??= options.spawn({ onResponse, onCrash: crash });

    return link;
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
        const id = nextId;

        nextId += 1;

        const settle = (outcome: MathOutcome): void => {
          finished = true;
          inflight.delete(key);
          resolve(outcome);
        };

        waiting.set(id, { key, settle });

        try {
          connection().send({ id, tex, display });
        } catch (error) {
          waiting.delete(id);
          settle({
            kind: "failed",
            message: error instanceof Error ? error.message : String(error),
          });
        }

        arm();
      });

      /* a start failure settles inside the executor */
      if (!finished) {
        inflight.set(key, pending);
      }

      return pending;
    },
  };
}
