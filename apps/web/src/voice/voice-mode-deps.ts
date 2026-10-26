import { insertIntoComposer } from "../composer/composer-insert.ts";
import { pickVoiceRecognizer } from "../dictation/dictation-source.ts";
import { browserMaker } from "../dictation/dictation-browser.ts";
import { shellDictation } from "../dictation/dictation-shell.ts";
import type { TranscriptStore } from "../transcript/transcript-store.ts";
import { voiceBlockReason } from "./voice-mode-block.ts";
import { createVoiceMode } from "./voice-mode-controller.ts";
import { browserClock } from "./voice-mode-clock.ts";
import { micClaims } from "./voice-mode-mic.ts";
import { capSegments } from "./voice-mode-rules.ts";
import { speakerOn } from "./voice-mode-speaker.ts";
import { browserToneContext, openTones, type Tones } from "./voice-mode-tones.ts";
import type { SendOutcome, VoiceController, VoiceDeps } from "./voice-mode-types.ts";
import { browserWakeLock, holdScreen } from "./voice-mode-wake-lock.ts";
import { reader, replySegments } from "./voice-read-aloud.ts";
import type { Ability } from "./voice-read-state.ts";
import { currentSpeed } from "./voice-speed-store.ts";
import { pickSynthesizer } from "./voice-synth-source.ts";

/* what the mounted chat knows now; read at each call */
export type LiveVoice = {
  send(text: string): SendOutcome;
  online: boolean;
  browserSpeech: boolean;
  language: string | null;
  silenceMs: number;
  tones: boolean;
};

export function synthAbility(): Ability {
  const synth = pickSynthesizer();

  if (synth === null) {
    return { kind: "none" };
  }

  const availability = synth.availability();

  return availability.kind === "ready"
    ? { kind: "ready" }
    : { kind: "blocked", message: availability.message };
}

export function blockReasonNow(live: LiveVoice, awaiting: boolean): string | null {
  return voiceBlockReason({
    synth: synthAbility(),
    recognizer: pickVoiceRecognizer({ browserSpeech: live.browserSpeech }) !== null,
    desktopApp: shellDictation() !== null,
    browserSpeechApi: browserMaker() !== null,
    awaiting,
  });
}

/* the real microphone, speaker, screen and chat for one conversation */
export function realVoiceDeps(store: TranscriptStore, live: () => LiveVoice): VoiceDeps {
  let tones: Tones | null = null;
  const awaiting = (): boolean => store.blocks.newestAwaiting() !== null;

  return {
    ...browserClock,
    block: () => blockReasonNow(live(), awaiting()),
    recognizer: () => pickVoiceRecognizer({ browserSpeech: live().browserSpeech }),
    language: () => live().language,
    silenceMs: () => live().silenceMs,
    runs: {
      activeRunId: () => store.activeRunId(),
      awaiting,
      subscribe: (listener) => store.blocks.subscribeAny(listener),
    },
    send: (text) => live().send(text),
    keep: (text) => insertIntoComposer(store.conversationId, text),
    online: () => live().online,
    reply: async (runId) => capSegments(await replySegments(store, runId), currentSpeed()),
    say: (lines, done) => speakerOn(reader)(store.conversationId, lines, done),
    tone: (kind) => tones?.play(kind),
    claim: () => micClaims.claim("voice"),
    hold() {
      const open = openTones(() => live().tones, browserToneContext);
      const letGo = holdScreen(browserWakeLock());

      tones = open;

      return () => {
        open.close();
        letGo();
        tones = null;
      };
    },
  };
}

export type ChatVoice = {
  voice: VoiceController;
  /* the mounted chat's newest values */
  attach(live: LiveVoice): void;
};

export function newVoiceMode(store: TranscriptStore): ChatVoice {
  let current: LiveVoice | null = null;
  const read = (): LiveVoice => {
    if (current === null) {
      throw new Error("voice mode ran before its chat was ready");
    }

    return current;
  };

  return {
    voice: createVoiceMode(realVoiceDeps(store, read)),
    attach(live) {
      current = live;
    },
  };
}
