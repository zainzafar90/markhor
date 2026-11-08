import type { Notice } from "./dictation-notice.ts";
import type { Recognizer, RecognizerEvent, TakeHandle } from "./dictation-recognizer.ts";
import { createTakeController } from "./dictation-take-controller.ts";
import type { TakeController } from "./dictation-take-types.ts";

type Timer = { at: number; fn: () => void; every: number | null };

/* a clock the test moves by hand */
export function fakeClock(): {
  now(): number;
  later(fn: () => void, ms: number): () => void;
  every(fn: () => void, ms: number): () => void;
  advance(ms: number): void;
  active(): number;
} {
  let now = 0;
  let next = 0;
  const timers = new Map<number, Timer>();
  const add = (fn: () => void, ms: number, every: number | null): (() => void) => {
    next += 1;
    const id = next;

    timers.set(id, { at: now + ms, fn, every });
    return () => void timers.delete(id);
  };

  return {
    now: () => now,
    later: (fn, ms) => add(fn, ms, null),
    every: (fn, ms) => add(fn, ms, ms),
    active: () => timers.size,
    advance(ms) {
      const end = now + ms;

      for (;;) {
        const due = [...timers].filter(([, timer]) => timer.at <= end);
        const first = due.toSorted((a, b) => a[1].at - b[1].at)[0];

        if (!first) {
          break;
        }

        const [id, timer] = first;

        now = timer.at;

        if (timer.every === null) {
          timers.delete(id);
        } else {
          timer.at += timer.every;
        }

        timer.fn();
      }

      now = end;
    },
  };
}

export type Rig = {
  controller: TakeController;
  clock: ReturnType<typeof fakeClock>;
  /* what the recognizer was asked to do */
  calls: string[];
  /* deliveries to the draft */
  delivered: { text: string; context: string }[];
  emit(event: RecognizerEvent): void;
  changes(): number;
};

export function rig(
  options: {
    notice?: Notice | null;
    recognizer?: boolean;
    foreground?: () => boolean;
    handle?: Partial<TakeHandle>;
  } = {},
): Rig {
  const clock = fakeClock();
  const calls: string[] = [];
  const delivered: { text: string; context: string }[] = [];
  let send: ((event: RecognizerEvent) => void) | null = null;
  let changes = 0;
  const handle: TakeHandle = {
    stop: () => void calls.push("stop"),
    cancel: () => (calls.push("cancel"), Promise.resolve(true)),
    ...options.handle,
  };
  const recognizer: Recognizer = {
    kind: "desktop",
    levels: true,
    start(start, emit) {
      calls.push(`start:${start.language}`);
      send = emit;
      return handle;
    },
  };
  const controller = createTakeController({
    recognizer: () => (options.recognizer === false ? null : recognizer),
    language: () => "en-GB",
    begin: () => "draft-1",
    finish(done) {
      delivered.push(done);
      return options.notice ?? null;
    },
    foreground: options.foreground ?? (() => true),
    ...clock,
  });

  controller.subscribe(() => void (changes += 1));

  return {
    controller,
    clock,
    calls,
    delivered,
    emit(event) {
      if (send === null) {
        throw new Error("no take has started");
      }

      send(event);
    },
    changes: () => changes,
  };
}
