import type { ToneKind } from "./voice-mode-types.ts";

type Param = {
  setValueAtTime(value: number, at: number): void;
  exponentialRampToValueAtTime(value: number, at: number): void;
};

export type ToneContext = {
  currentTime: number;
  destination: object;
  createOscillator(): {
    type: string;
    frequency: { value: number };
    connect(node: object): void;
    start(at: number): void;
    stop(at: number): void;
  };
  createGain(): { gain: Param; connect(node: object): void };
  resume(): Promise<void>;
  close(): Promise<void>;
};

/* done runs after the tone; returns cancel */
export type Tones = { play(kind: ToneKind, done?: () => void): () => void; close(): void };

type Note = { hz: number; at: number };

const NOTES: Record<ToneKind, readonly Note[]> = {
  listening: [{ hz: 660, at: 0 }],
  sent: [
    { hz: 523, at: 0 },
    { hz: 784, at: 0.09 },
  ],
  reply: [
    { hz: 784, at: 0 },
    { hz: 988, at: 0.1 },
  ],
};

const NOTE_SECONDS = 0.12;

const PEAK = 0.05;

function isConstructor(value: unknown): value is new () => ToneContext {
  return typeof value === "function";
}

export function browserToneContext(): ToneContext | null {
  const standard: unknown = Reflect.get(window, "AudioContext");
  const prefixed: unknown = Reflect.get(window, "webkitAudioContext");
  const Ctor = [standard, prefixed].find(isConstructor);

  if (Ctor === undefined) {
    return null;
  }

  try {
    return new Ctor();
  } catch (error) {
    console.warn("markhor: voice mode tones unavailable", error);

    return null;
  }
}

function beep(context: ToneContext, note: Note): void {
  const oscillator = context.createOscillator();
  const volume = context.createGain();
  const start = context.currentTime + note.at;

  oscillator.type = "sine";
  oscillator.frequency.value = note.hz;
  volume.gain.setValueAtTime(PEAK, start);
  volume.gain.exponentialRampToValueAtTime(0.0001, start + NOTE_SECONDS);
  oscillator.connect(volume);
  volume.connect(context.destination);
  oscillator.start(start);
  oscillator.stop(start + NOTE_SECONDS);
}

function toneMs(kind: ToneKind): number {
  return Math.max(...NOTES[kind].map((note) => note.at + NOTE_SECONDS)) * 1000;
}

function warnBlocked(error: unknown): void {
  console.warn("markhor: tones blocked", error);
}

/* create on a user tap; browsers block otherwise */
export function openTones(enabled: () => boolean, make: () => ToneContext | null): Tones {
  const context = make();
  const pending = new Set<() => void>();
  let open = context !== null;

  return {
    play(kind, done) {
      if (!open || context === null || !enabled()) {
        done?.();

        return () => {};
      }

      let timer: ReturnType<typeof setTimeout> | undefined;
      const cancel = (): void => {
        pending.delete(cancel);
        clearTimeout(timer);
        timer = undefined;
        done = undefined;
      };
      const resumed = context.resume().catch(warnBlocked);

      NOTES[kind].forEach((note) => beep(context, note));
      pending.add(cancel);
      void resumed.then(() => {
        if (done === undefined) {
          return;
        }

        timer = setTimeout(() => {
          const finish = done;

          cancel();
          finish?.();
        }, toneMs(kind));
      });

      return cancel;
    },
    close() {
      if (!open || context === null) {
        return;
      }

      open = false;
      [...pending].forEach((cancel) => cancel());
      context
        .close()
        .catch((error: unknown) => console.warn("markhor: tones did not close", error));
    },
  };
}
