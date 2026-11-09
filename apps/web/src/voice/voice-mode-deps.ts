import { browserClock } from "../ui/browser-clock.ts";
import { insertIntoComposer } from "../composer/composer-insert.ts";
import { pickVoiceRecognizer } from "../dictation/dictation-source.ts";
import { browserMaker } from "../dictation/dictation-browser.ts";
import { shellDictation } from "../dictation/dictation-shell.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import type { TranscriptSource } from "../transcript/store/transcript-store-types.ts";
import { voiceBlockReason } from "./voice-mode-block.ts";
import { createVoiceMode } from "./voice-mode-controller.ts";
import { micClaims } from "./voice-mode-mic.ts";
import { speakerOn } from "./voice-mode-speaker.ts";
import { browserToneContext, openTones, type Tones } from "./voice-mode-tones.ts";
import type { SendOutcome, VoiceController, VoiceDeps } from "./voice-mode-types.ts";
import { browserWakeLock, holdScreen } from "./voice-mode-wake-lock.ts";
import { reader, replySegments } from "./voice-read-aloud.ts";
import { synthAbility } from "./voice-read-state.ts";

export type LiveVoice = {
  send(text: string): SendOutcome;
  online: boolean;
  browserSpeech: boolean;
  language: string | null;
  silenceMs: number;
  tones: boolean;
};

export function blockReasonNow(live: LiveVoice, awaiting: boolean): string | null {
  return voiceBlockReason({
    synth: synthAbility(),
    recognizer: pickVoiceRecognizer({ browserSpeech: live.browserSpeech }) !== null,
    desktopApp: shellDictation() !== null,
    browserSpeechApi: browserMaker() !== null,
    awaiting,
  });
}

function realVoiceDeps(
  store: TranscriptStore,
  live: () => LiveVoice,
  source: TranscriptSource,
): VoiceDeps {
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
    reading: reader,
    send: (text) => live().send(text),
    keep: (text) => insertIntoComposer(store.conversationId, text),
    online: () => live().online,
    reply: (runId) => replySegments(store, runId, source),
    say: (lines, done) => speakerOn(reader)(store.conversationId, lines, done),
    tone(kind, done) {
      if (tones === null) {
        done?.();

        return () => {};
      }

      return tones.play(kind, done);
    },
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

type ChatVoice = {
  voice: VoiceController;
  attach(live: LiveVoice): void;
};

export function newVoiceMode(store: TranscriptStore, source: TranscriptSource): ChatVoice {
  let current: LiveVoice | null = null;
  const read = (): LiveVoice => {
    if (current === null) {
      throw new Error("voice mode ran before its chat was ready");
    }

    return current;
  };

  const voice = createVoiceMode(realVoiceDeps(store, read, source));

  return {
    voice,
    attach(live) {
      current = live;
      voice.recheck();
    },
  };
}
