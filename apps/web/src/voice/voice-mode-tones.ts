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

/* play returns milliseconds the tone sounds */
export type Tones = { play(kind: ToneKind): number; close(): void };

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

/* create on a user tap; browsers block otherwise */
export function openTones(enabled: () => boolean, make: () => ToneContext | null): Tones {
  const context = make();
  let open = context !== null;

  return {
    play(kind) {
      if (!open || context === null || !enabled()) {
        return 0;
      }

      context.resume().catch((error: unknown) => console.warn("markhor: tones blocked", error));
      NOTES[kind].forEach((note) => beep(context, note));

      return Math.max(...NOTES[kind].map((note) => note.at + NOTE_SECONDS)) * 1000;
    },
    close() {
      if (!open || context === null) {
        return;
      }

      open = false;
      context
        .close()
        .catch((error: unknown) => console.warn("markhor: tones did not close", error));
    },
  };
}
