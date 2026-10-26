import type { DiagramResult, Drawing, FrameClient } from "./rich-diagram-frame-client.ts";
import type { DiagramTheme } from "./rich-diagram-protocol.ts";

/* proposal 32 MiB, as the spec's S33 cache */
export const DIAGRAM_CACHE_BYTES = 32 * 1024 * 1024;

export type DiagramService = {
  peek(source: string, theme: DiagramTheme): DiagramResult | undefined;
  draw(source: string, theme: DiagramTheme): Drawing;
};

export type DiagramServiceOptions = { client: FrameClient; budgetBytes: number };

type Entry = { result: DiagramResult; bytes: number; signature: string };

type Shared = { drawing: Drawing; askers: number };

const noop = (): void => undefined;

function keyOf(source: string, theme: DiagramTheme): string {
  return `${theme.signature}\u0000${source}`;
}

function sizeOf(source: string, result: DiagramResult): number {
  return 400 + source.length * 2 + (result.kind === "drawn" ? result.svg.length * 2 : 0);
}

/* only a verdict about the diagram is worth keeping */
function keepable(result: DiagramResult): boolean {
  return result.kind === "drawn" || (result.kind === "failed" && !result.transient);
}

/* pictures cached per source and theme; one render per diagram */
export function createDiagramService(options: DiagramServiceOptions): DiagramService {
  const cache = new Map<string, Entry>();
  const inflight = new Map<string, Shared>();
  let used = 0;
  let activeTheme = "";

  function remember(key: string, signature: string, source: string, result: DiagramResult): void {
    const bytes = sizeOf(source, result);

    const previous = cache.get(key);

    if (previous !== undefined) {
      used -= previous.bytes;
      cache.delete(key);
    }

    cache.set(key, { result, bytes, signature });
    used += bytes;

    for (const [oldest, entry] of cache) {
      if (used <= options.budgetBytes) {
        break;
      }

      cache.delete(oldest);
      used -= entry.bytes;
    }
  }

  /* another theme's pictures can never show again */
  function dropOtherThemes(signature: string): void {
    if (signature === activeTheme) {
      return;
    }

    activeTheme = signature;

    for (const [key, entry] of cache) {
      if (entry.signature !== signature) {
        cache.delete(key);
        used -= entry.bytes;
      }
    }
  }

  function join(key: string, shared: Shared): Drawing {
    let done = false;
    let leave: (result: DiagramResult) => void = noop;
    const result = new Promise<DiagramResult>((resolve) => {
      leave = resolve;
      void shared.drawing.result.then((outcome) => {
        done = true;
        resolve(outcome);
      });
    });

    shared.askers += 1;

    return {
      result,
      cancel() {
        if (done) {
          return;
        }

        done = true;
        leave({ kind: "cancelled" });
        shared.askers -= 1;

        if (shared.askers === 0) {
          inflight.delete(key);
          shared.drawing.cancel();
        }
      },
    };
  }

  return {
    peek(source, theme) {
      return cache.get(keyOf(source, theme))?.result;
    },
    draw(source, theme) {
      const key = keyOf(source, theme);

      dropOtherThemes(theme.signature);

      const hit = cache.get(key);

      if (hit !== undefined) {
        return { result: Promise.resolve(hit.result), cancel: () => undefined };
      }

      const existing = inflight.get(key);

      if (existing !== undefined) {
        return join(key, existing);
      }

      const drawing = options.client.draw(source, theme);
      const shared: Shared = { drawing, askers: 0 };

      inflight.set(key, shared);
      void drawing.result.then((outcome) => {
        if (inflight.get(key) === shared) {
          inflight.delete(key);
        }

        if (keepable(outcome) && theme.signature === activeTheme) {
          remember(key, theme.signature, source, outcome);
        }
      });

      return join(key, shared);
    },
  };
}
