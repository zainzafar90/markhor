import type { Notice } from "../dictation/dictation-notice.ts";
import type { Segment } from "./voice-speakable.ts";
import type { EndReason } from "./voice-mode-types.ts";

function info(text: string): Notice {
  return { kind: "info", text, action: null };
}

export function problem(text: string): Notice {
  return { kind: "error", text, action: null };
}

export const NEEDS_YOU = "The agent needs you; it's on screen";

export const QUEUED = "Queued";

export const OFFLINE_SEND = "Not connected; it will send when back";

export const IN_COMPOSER = info("Your words are in the composer");

export const STOPPED_EARLY = info("Listening stopped early. Your words are in the composer");

export const STOPPED_QUIET = info("Listening stopped. Tap to listen again");

export const CAPPED = info("Stopped at the 2 minute limit. Your words are in the composer");

export const NO_SPEECH = info("No speech heard");

export const NOTHING_TO_READ = info("Nothing to read in this reply; it is on screen");

export const NOT_READ = problem("Could not read this reply; it is on screen");

export const NEEDS_YOU_NOTICE = info(NEEDS_YOU);

export const DICTATION_BUSY = problem("Dictation is using the microphone");

export function note(text: string): Segment[] {
  return [{ blockId: "voice-mode", blockIndex: -1, text }];
}

export function endNotice(reason: EndReason): Notice | null {
  if (reason === "hidden") {
    return info("Voice mode stopped when the page was hidden");
  }

  if (reason === "consent") {
    return info("Voice mode stopped because browser speech was turned off");
  }

  return reason === "idle" ? info("Voice mode stopped after 2 minutes of silence") : null;
}
