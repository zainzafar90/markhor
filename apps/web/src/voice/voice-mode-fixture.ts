import { fakeClock } from "../dictation/dictation-take-fixture.ts";
import { createVoiceMode } from "./voice-mode-controller.ts";
import type { Segment } from "./voice-speakable.ts";
import { fakeMic, type FakeMic } from "./voice-mode-take-fixture.ts";
import type {
  SendOutcome,
  SpeakOutcome,
  VoiceController,
  VoiceDeps,
  VoiceState,
} from "./voice-mode-types.ts";

export type Said = { lines: string[]; done(outcome: SpeakOutcome): void; cancelled: boolean };

/* every dependency of voice mode, driven by hand */
export type VoiceEnv = {
  voice: VoiceController;
  clock: ReturnType<typeof fakeClock>;
  mic: FakeMic;
  sent: string[];
  kept: string[];
  tones: string[];
  said: Said[];
  held: { mic: number; screen: number };
  run: { active: string | null; awaiting: boolean; change(): void };
  replies: Segment[][];
  setReply(segments: Segment[] | Error): void;
  options: { sendResult: SendOutcome; blocked: string | null; online: boolean; claimable: boolean };
  view(): VoiceState["view"]["phase"];
  notice(): string | null;
  /* the mic hears a sentence, then the pause ends it */
  speakAndPause(text: string): void;
};

export const piece = (text: string): Segment => ({ blockId: "b", blockIndex: 0, text });

export function voiceEnv(): VoiceEnv {
  const clock = fakeClock();
  const mic = fakeMic();
  const listeners = new Set<() => void>();
  const sent: string[] = [];
  const kept: string[] = [];
  const tones: string[] = [];
  const said: Said[] = [];
  const held = { mic: 0, screen: 0 };
  const run: VoiceEnv["run"] = {
    active: null,
    awaiting: false,
    change: () => listeners.forEach((listener) => listener()),
  };
  const options: VoiceEnv["options"] = {
    sendResult: { kind: "sent" },
    blocked: null,
    online: true,
    claimable: true,
  };
  let reply: Segment[] | Error = [piece("All done.")];
  const replies: Segment[][] = [];
  const deps: VoiceDeps = {
    ...clock,
    block: () => options.blocked,
    recognizer: () => mic.recognizer,
    language: () => null,
    silenceMs: () => 1_200,
    runs: {
      activeRunId: () => run.active,
      awaiting: () => run.awaiting,
      subscribe(listener) {
        listeners.add(listener);

        return () => listeners.delete(listener);
      },
    },
    send(text) {
      if (options.sendResult.kind === "sent") {
        sent.push(text);
      }

      return options.sendResult;
    },
    keep: (text) => kept.push(text),
    online: () => options.online,
    reply() {
      return reply instanceof Error ? Promise.reject(reply) : Promise.resolve(reply);
    },
    say(lines, done) {
      const entry: Said = { lines: lines.map((line) => line.text), done, cancelled: false };

      said.push(entry);
      replies.push([...lines]);

      return () => void (entry.cancelled = true);
    },
    tone: (kind) => tones.push(kind),
    claim() {
      if (!options.claimable) {
        return null;
      }

      held.mic += 1;

      return () => void (held.mic -= 1);
    },
    hold() {
      held.screen += 1;

      return () => void (held.screen -= 1);
    },
  };
  const voice = createVoiceMode(deps);
  const env: VoiceEnv = {
    voice,
    clock,
    mic,
    sent,
    kept,
    tones,
    said,
    held,
    run,
    replies,
    setReply: (next) => void (reply = next),
    options,
    view: () => voice.get().view.phase,
    notice: () => voice.get().notice?.text ?? null,
    speakAndPause(text) {
      mic.open();
      mic.say(text);
      clock.advance(1_300);
      mic.emit({ kind: "final", text });
    },
  };

  return env;
}

/* flush promise callbacks queued by the controller */
export async function settle(): Promise<void> {
  await Promise.resolve();
  await Promise.resolve();
}
