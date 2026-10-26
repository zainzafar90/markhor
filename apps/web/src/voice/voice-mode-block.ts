import { NEEDS_YOU } from "./voice-mode-notices.ts";
import type { Ability } from "./voice-read-state.ts";

export type BlockInput = {
  synth: Ability;
  recognizer: boolean;
  desktopApp: boolean;
  browserSpeechApi: boolean;
  awaiting: boolean;
};

const OPT_IN =
  "Turn on your browser's speech recognition in Settings to use voice mode. Your browser sends the audio to its own speech service.";

/* why voice mode cannot start here, or null */
export function voiceBlockReason(input: BlockInput): string | null {
  if (!input.recognizer) {
    if (input.desktopApp) {
      return "The microphone is not available to Zenro";
    }

    return input.browserSpeechApi
      ? OPT_IN
      : "Voice mode needs the Zenro app, or a browser with speech recognition";
  }

  if (input.synth.kind === "none") {
    return "This device cannot speak replies, so voice mode is off";
  }

  if (input.synth.kind === "blocked") {
    return input.synth.message;
  }

  return input.awaiting ? NEEDS_YOU : null;
}
