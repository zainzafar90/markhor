import { fakeClock } from "../dictation/dictation-take-fixture.ts";
import { createVoiceMode } from "./voice-mode-controller.ts";
import { piece } from "./voice-mode-fixture.ts";
import { speakerOn } from "./voice-mode-speaker.ts";
import { fakeMic, type FakeMic } from "./voice-mode-take-fixture.ts";
import type { VoiceController, VoiceDeps } from "./voice-mode-types.ts";
import { createReader } from "./voice-reader.ts";
import { fakeSynth, type Spoken } from "./voice-reader-fixture.ts";
import type { Reader } from "./voice-reader-types.ts";

type PlaybackRig = {
  clock: ReturnType<typeof fakeClock>;
  mic: FakeMic;
  reader: Reader;
  voice: VoiceController;
  sent: string[];
  kept: string[];
  spoken: Spoken[];
  cancelledWhenSpeechStarted: number[];
  setRun(next: string | null): void;
  setAwaiting(next: boolean): void;
};

export function playbackRig(options: { cancel?: () => Promise<boolean> } = {}): PlaybackRig {
  const clock = fakeClock();
  const mic = fakeMic();
  const speech = fakeSynth();
  const cancelledWhenSpeechStarted: number[] = [];
  const synth = {
    ...speech.synth,
    speak: (...args: Parameters<typeof speech.synth.speak>) => {
      cancelledWhenSpeechStarted.push(mic.counts.cancels);
      return speech.synth.speak(...args);
    },
  };
  const reader = createReader({ synth: () => synth, rate: () => 1 });
  const sent: string[] = [];
  const kept: string[] = [];
  const runListeners = new Set<() => void>();
  let active: string | null = null;
  let awaiting = false;
  const deps: VoiceDeps = {
    ...clock,
    reading: reader,
    block: () => null,
    recognizer: () => ({
      ...mic.recognizer,
      start(start, emit) {
        const handle = mic.recognizer.start(start, emit);

        return {
          stop: () => handle.stop(),
          cancel() {
            const closed = handle.cancel();
            return options.cancel?.() ?? closed;
          },
        };
      },
    }),
    language: () => null,
    silenceMs: () => 1_200,
    runs: {
      activeRunId: () => active,
      awaiting: () => awaiting,
      subscribe(listener) {
        runListeners.add(listener);
        return () => void runListeners.delete(listener);
      },
    },
    send: (text) => (sent.push(text), { kind: "sent" }),
    keep: (text) => void kept.push(text),
    online: () => true,
    reply: () => Promise.resolve([piece("voice reply")]),
    say: (lines, done) => speakerOn(reader)("c1", lines, done),
    tone(_kind, done) {
      done?.();

      return () => {};
    },
    claim: () => () => {},
    hold: () => () => {},
  };
  const voice = createVoiceMode(deps);

  return {
    clock,
    mic,
    reader,
    voice,
    sent,
    kept,
    spoken: speech.spoken,
    cancelledWhenSpeechStarted,
    setRun(next) {
      active = next;
      runListeners.forEach((listener) => listener());
    },
    setAwaiting(next) {
      awaiting = next;
      runListeners.forEach((listener) => listener());
    },
  };
}
