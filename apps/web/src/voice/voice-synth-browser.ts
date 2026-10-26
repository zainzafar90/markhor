import type { Availability, SpeakHandle, Synthesizer } from "./voice-synth-types.ts";

export type VoiceInfo = { id: string; lang: string; localService: boolean; isDefault: boolean };

export type SpeakRequest = { text: string; rate: number; lang: string | null; voiceId: string };

/* the browser's speech API, narrowed; voice-synth-browser-api.ts adapts the real one */
export type BrowserSpeech = {
  voices(): readonly VoiceInfo[];
  onVoicesChanged(listener: () => void): () => void;
  speak(
    request: SpeakRequest,
    events: { onEnd(): void; onError(message: string): void },
  ): SpeakHandle;
};

export const NO_LOCAL_VOICE = "No on-device voice here";

function normal(tag: string): string {
  return tag.replace("_", "-").toLowerCase();
}

function primary(tag: string): string {
  return normal(tag).split("-")[0] ?? "";
}

function forLanguage(voices: readonly VoiceInfo[], tag: string): VoiceInfo | undefined {
  return (
    voices.find((voice) => normal(voice.lang) === normal(tag)) ??
    voices.find((voice) => primary(voice.lang) === primary(tag))
  );
}

/* only on-device voices are ever candidates: text must not leave */
export function pickVoice(
  voices: readonly VoiceInfo[],
  language: string | null,
  pageLanguage: string,
): VoiceInfo | null {
  const local = voices.filter((voice) => voice.localService);
  const wanted = language === null ? undefined : forLanguage(local, language);

  return (
    wanted ??
    local.find((voice) => voice.isDefault) ??
    forLanguage(local, pageLanguage) ??
    local[0] ??
    null
  );
}

export type BrowserEnv = {
  api: BrowserSpeech;
  /* the dictation language; null follows the system */
  language(): string | null;
  pageLanguage(): string;
};

export function browserSynthesizer(env: BrowserEnv): Synthesizer {
  function availability(): Availability {
    return env.api.voices().some((voice) => voice.localService)
      ? { kind: "ready" }
      : { kind: "none", message: NO_LOCAL_VOICE };
  }

  return {
    kind: "browser",
    availability,
    subscribe: (listener) => env.api.onVoicesChanged(listener),
    speak(text, rate, events) {
      const language = env.language();
      const voice = pickVoice(env.api.voices(), language, env.pageLanguage());

      if (voice === null) {
        throw new Error(NO_LOCAL_VOICE);
      }

      return env.api.speak(
        { text, rate, lang: language, voiceId: voice.id },
        {
          onEnd: events.onEnd,
          onError: (message) => events.onError({ message: `The voice failed: ${message}` }),
        },
      );
    },
  };
}
