import type { Failure, RecognizerKind } from "./dictation-recognizer.ts";

export type Notice = {
  kind: "info" | "error";
  text: string;
  /* desktop only: a button next to the text */
  action: "open-settings" | null;
};

function info(text: string): Notice {
  return { kind: "info", text, action: null };
}

export const HINT = info("Hold to talk, or tap to start");
export const ADDED_AT_END = info("Added at the end");
export const NO_SPEECH = info("No speech heard");
/* words come back so they can be copied */
export function notSavedNotice(text: string): Notice {
  return { kind: "error", text: `Could not save what you said: ${text}`, action: null };
}

export const MIC_MAY_BE_ON: Notice = {
  kind: "error",
  text: "Microphone may still be on. Reload to stop it.",
  action: null,
};

export const CAPPED = info("Stopped at the 2 minute limit");

const DENIED_APP =
  "Allow Microphone and Speech Recognition for Markhor in System Settings → Privacy & Security";

const NO_DOWNLOAD = "add the language in System Settings → Keyboard → Dictation";

export function noticeForFailure(failure: Failure, kind: RecognizerKind): Notice {
  if (failure.reason === "no-speech") {
    return NO_SPEECH;
  }

  if (failure.reason === "denied" && kind === "desktop") {
    return { kind: "error", text: DENIED_APP, action: "open-settings" };
  }

  if (failure.reason === "unsupported-language" && kind === "desktop") {
    return { kind: "error", text: `${failure.message}; ${NO_DOWNLOAD}`, action: "open-settings" };
  }

  return { kind: "error", text: failure.message, action: null };
}
