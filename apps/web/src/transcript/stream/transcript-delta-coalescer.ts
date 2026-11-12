/* ported from T3 Code (MIT): apps/server/src/orchestration-v2/Adapters/ProviderTextDeltaCoalescer.ts */
import type { MarkhorEvent } from "../../contract/run/event-contract.ts";

export type DeltaEvent = Extract<MarkhorEvent, { type: "run.text" | "run.reasoning" }>;

export type FrameScheduler = {
  request(run: () => void): number;
  cancel(handle: number): void;
};

export type DeltaCoalescer = {
  push(event: DeltaEvent): void;
  flush(): void;
  dispose(): void;
};

export function isDelta(event: MarkhorEvent): event is DeltaEvent {
  return event.type === "run.text" || event.type === "run.reasoning";
}

/* null outside a browser */
export function browserFrames(): FrameScheduler | null {
  if (typeof globalThis.requestAnimationFrame !== "function") {
    return null;
  }

  const pending = new Set<number>();
  let next = 0;
  /* one microtask flush per frame */
  let spent = false;

  function spend(): void {
    if (!spent) {
      spent = true;
      globalThis.requestAnimationFrame(() => {
        spent = false;
      });
    }
  }

  return {
    request(run) {
      const handle = (next += 1);
      const go = (): void => {
        if (pending.delete(handle)) {
          spend();
          run();
        }
      };

      pending.add(handle);

      if (spent) {
        globalThis.requestAnimationFrame(go);
      } else {
        globalThis.queueMicrotask(go);
      }

      return handle;
    },
    cancel: (handle) => void pending.delete(handle),
  };
}

function merged(held: DeltaEvent, next: DeltaEvent): DeltaEvent {
  return { ...held, seq: next.seq, data: { ...held.data, text: held.data.text + next.data.text } };
}

export function createDeltaCoalescer(
  apply: (events: DeltaEvent[]) => void,
  frames: FrameScheduler | null,
): DeltaCoalescer {
  /* first-seen order creates blocks in order */
  let held = new Map<string, DeltaEvent>();
  let frame: number | null = null;

  function flush(): void {
    if (frame !== null) {
      frames?.cancel(frame);
      frame = null;
    }

    if (held.size === 0) {
      return;
    }

    const due = [...held.values()];

    held = new Map();
    apply(due);
  }

  return {
    push(event) {
      if (frames === null) {
        apply([event]);
        return;
      }

      const key = `${event.type}:${event.data.block_id}`;
      const earlier = held.get(key);

      held.set(key, earlier === undefined ? event : merged(earlier, event));

      /* one frame only while deltas arrive */
      frame ??= frames.request(flush);
    },
    flush,
    dispose() {
      if (frame !== null) {
        frames?.cancel(frame);
      }

      frame = null;
      held = new Map();
    },
  };
}
