import { NO_LOCAL_VOICE, type BrowserSpeech, type VoiceInfo } from "./voice-synth-browser.ts";

function infoOf(voice: SpeechSynthesisVoice): VoiceInfo {
  return {
    id: voice.voiceURI,
    lang: voice.lang,
    localService: voice.localService,
    isDefault: voice.default,
  };
}

/* held so the browser cannot collect it before the end event */
let speaking: SpeechSynthesisUtterance | null = null;

function adapt(synthesis: SpeechSynthesis): BrowserSpeech {
  return {
    voices: () => synthesis.getVoices().map(infoOf),
    onVoicesChanged(listener) {
      synthesis.addEventListener("voiceschanged", listener);

      return () => synthesis.removeEventListener("voiceschanged", listener);
    },
    speak(request, events) {
      const voice = synthesis
        .getVoices()
        .find((candidate) => candidate.voiceURI === request.voiceId);

      if (voice === undefined) {
        throw new Error(NO_LOCAL_VOICE);
      }

      const utterance = new SpeechSynthesisUtterance(request.text);
      let live = true;

      utterance.voice = voice;
      utterance.rate = request.rate;

      if (request.lang !== null) {
        utterance.lang = request.lang;
      }

      utterance.addEventListener("end", () => live && events.onEnd());
      utterance.addEventListener("error", (event) => live && events.onError(event.error));
      speaking = utterance;
      synthesis.speak(utterance);

      return {
        pause: () => synthesis.pause(),
        resume: () => synthesis.resume(),
        cancel() {
          live = false;

          if (speaking === utterance) {
            speaking = null;
          }

          synthesis.cancel();
          synthesis.resume();
        },
      };
    },
  };
}

/* null where the browser has no speech synthesis */
export function realBrowserSpeech(): BrowserSpeech | null {
  const synthesis: unknown = Reflect.get(window, "speechSynthesis");
  const utterance: unknown = Reflect.get(window, "SpeechSynthesisUtterance");

  /* typeof is safe where the constructor is absent */
  return typeof SpeechSynthesis === "function" &&
    synthesis instanceof SpeechSynthesis &&
    typeof utterance === "function"
    ? adapt(synthesis)
    : null;
}
