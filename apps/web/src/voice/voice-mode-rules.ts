import { REST_ON_SCREEN, type Segment } from "./voice-speakable.ts";

/* end of speech: this much quiet after words */
export const SILENCE_MS = 1_200;

/* the words show this long before they send */
export const CONFIRM_MS = 2_000;

/* no words for this long ends voice mode; talking this long is capped */
export const IDLE_MS = 120_000;

export const SPEAK_CAP_SECONDS = 90;

const WORDS_PER_SECOND = 2.5;

export type ListenVerdict = "continue" | "end-of-speech" | "idle" | "cap";

export function listenVerdict(input: {
  elapsedMs: number;
  quietMs: number;
  heard: boolean;
  silenceMs: number;
}): ListenVerdict {
  if (input.heard && input.quietMs >= input.silenceMs) {
    return "end-of-speech";
  }

  if (input.elapsedMs < IDLE_MS) {
    return "continue";
  }

  return input.heard ? "cap" : "idle";
}

function wordsOf(text: string): string[] {
  return text.split(/\s+/).filter((word) => word !== "");
}

/* spoken pieces up to the cap, then the rest-on-screen note; pure */
export function capSegments(segments: readonly Segment[], rate: number): Segment[] {
  let budget = SPEAK_CAP_SECONDS * WORDS_PER_SECOND * rate;
  const kept: Segment[] = [];

  for (const segment of segments) {
    const words = wordsOf(segment.text);

    if (words.length <= budget) {
      kept.push(segment);
      budget -= words.length;
      continue;
    }

    if (kept.length === 0 && budget >= 1) {
      kept.push({ ...segment, text: words.slice(0, Math.floor(budget)).join(" ") });
    }

    kept.push({ blockId: segment.blockId, blockIndex: -1, text: REST_ON_SCREEN });
    return kept;
  }

  return kept;
}
