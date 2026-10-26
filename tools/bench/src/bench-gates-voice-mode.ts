import { atMost, ms, type Gate } from "./bench-gate-builders.ts";
import { plainGate, zeroGate } from "./bench-gate-counts.ts";
import { check } from "./bench-gates-voice.ts";
import { p50And95, type Note } from "./bench-notes.ts";
import { percentile } from "./bench-stats.ts";
import type { VoiceModeResult } from "./scenario-voice-mode.ts";

const SCENARIO = "S44";
const SEND_MS = 300;
const FIRST_WORD_MS = 400;

/* S44 voice mode from the wave 5 voice spec; the real mic and speaker are a manual Mac run */
export function voiceModeGates(result: VoiceModeResult): Gate[] {
  const send = percentile(result.sendAfterWindowMs, 0.95);
  const word = percentile(result.firstWordMs, 0.95);
  const idle = result.idle.starts + result.idle.speaks + result.idle.listeners;

  return [
    plainGate(
      SCENARIO,
      "Voice mode: edit window end to message posted, p95",
      `≤ ${SEND_MS} ms`,
      `${ms(send)} (${result.sendAfterWindowMs.length} samples)`,
      send,
      atMost(send, SEND_MS),
    ),
    plainGate(
      SCENARIO,
      "Voice mode: reply finished to first spoken word, p95",
      `≤ ${FIRST_WORD_MS} ms`,
      `${ms(word)} (${result.firstWordMs.length} samples)`,
      word,
      atMost(word, FIRST_WORD_MS),
    ),
    zeroGate(SCENARIO, "Voice mode off: mic starts, speech calls and listeners", idle),
    check(
      "A spoken turn is sent, read aloud, then the mic opens again",
      result.loopClosed,
      "looped",
      "did not loop",
    ),
    check("Words that keep coming are not sent", result.talkingNotSent, "held", "sent early"),
    check(
      "Escape ends voice mode and closes the mic",
      result.escapeClosedMic,
      "closed",
      "mic stayed open",
    ),
    check(
      "Hiding the page closes the mic and ends voice mode",
      result.hiddenClosedMic,
      "closed",
      "mic stayed open",
    ),
  ];
}

export function voiceModeNotes(result: VoiceModeResult): Note[] {
  return [
    {
      scenario: SCENARIO,
      name: "Voice mode edit window end to posted, p50 / p95",
      value: p50And95(result.sendAfterWindowMs),
    },
    {
      scenario: SCENARIO,
      name: "Voice mode reply finished to first word, p50 / p95",
      value: p50And95(result.firstWordMs),
    },
    {
      scenario: SCENARIO,
      name: "Voice mode method",
      value:
        "a fake shell recognizer and voice answer at once, so only the page is timed. " +
        "Speech end to sent with the macOS recognizer and the real speaker are a manual run on the bundled app",
    },
  ];
}
