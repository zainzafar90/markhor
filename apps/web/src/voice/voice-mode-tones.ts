import type { ToneKind } from "./voice-mode-types.ts";

type Param = {
  setValueAtTime(value: number, at: number): void;
  exponentialRampToValueAtTime(value: number, at: number): void;
};

/* the web audio subset the tones use */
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

export type Tones = { play(kind: ToneKind): void; close(): void };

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

/* soft: well under full volume */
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
    console.warn("zenro: voice mode tones unavailable", error);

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

/* made on the user's tap so the browser lets it sound; close ends it */
export function openTones(enabled: () => boolean, make: () => ToneContext | null): Tones {
  const context = make();
  let open = context !== null;

  return {
    play(kind) {
      if (!open || context === null || !enabled()) {
        return;
      }

      context.resume().catch((error: unknown) => console.warn("zenro: tones blocked", error));
      NOTES[kind].forEach((note) => beep(context, note));
    },
    close() {
      if (!open || context === null) {
        return;
      }

      open = false;
      context.close().catch((error: unknown) => console.warn("zenro: tones did not close", error));
    },
  };
}
