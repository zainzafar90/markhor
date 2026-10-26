import { atMost, noLongTasks, within, type Gate } from "./bench-gate-builders.ts";
import { p50And95, type Note } from "./bench-notes.ts";
import type { DictationResult, Idle } from "./scenario-dictation.ts";

const SCENARIO = "S27";
const LISTENING_MS = 300;
const TEXT_MS = 800;
const PARTIALS_PER_S = 10;
const KEY_MS = 16;

const aligned = (result: DictationResult): number[] => result.keys.map((key) => key.alignedMs);

/* anything alive or asked of the app while no take is open */
function idleCost(idle: Idle, expectedStarts: number): number {
  return Math.abs(idle.starts - expectedStarts) + idle.languages + idle.listeners + idle.ticks;
}

function plain(name: string, target: string, measured: string, value: number, pass: boolean): Gate {
  return { scenario: SCENARIO, name, target, measured, value, kind: "plain", pass };
}

/* S27 from the wave 3 dictation spec; the native half is a manual Mac run */
export function dictationGates(result: DictationResult, takes: number): Gate[] {
  const perSecond = result.partials.changes / (result.partials.windowMs / 1_000);
  const idle = idleCost(result.idleBefore, 0) + idleCost(result.idleAfter, takes + 2);

  return [
    within(
      SCENARIO,
      "Press → Listening painted p95, page side with no native delay",
      result.pressToListening,
      LISTENING_MS,
    ),
    within(
      SCENARIO,
      "Release → 10 s of speech painted in the box p95, page side",
      result.releaseToText,
      TEXT_MS,
    ),
    plain(
      "Partial text updates a second at 50 partials a second",
      `≤ ${PARTIALS_PER_S}/s`,
      `${perSecond.toFixed(1)}/s (${result.partials.changes} of ${result.partials.sent} sent)`,
      perSecond,
      atMost(perSecond, PARTIALS_PER_S),
    ),
    noLongTasks(SCENARIO, "Long tasks across a take at 50 partials a second", result.longTasks),
    within(
      SCENARIO,
      "Keystroke → paint p95 with the mic mounted (S11 path), frame-aligned",
      aligned(result),
      KEY_MS,
    ),
    plain(
      "Recognizer starts, language lookups, listeners or ticks alive while idle",
      "0",
      String(idle),
      idle,
      idle === 0,
    ),
    {
      scenario: SCENARIO,
      name: "A draft typed on mid-take still gets the speech, at the end, with a note",
      target: "kept",
      measured: result.draftKept ? "kept" : "lost",
      value: result.draftKept ? 1 : 0,
      kind: "check",
      pass: result.draftKept,
    },
  ];
}

export function dictationNotes(result: DictationResult): Note[] {
  return [
    {
      scenario: SCENARIO,
      name: "Press → Listening raw p50 / p95 (vsync wait included)",
      value: p50And95(result.pressToListening),
    },
    {
      scenario: SCENARIO,
      name: "Release → words raw p50 / p95",
      value: p50And95(result.releaseToText),
    },
    {
      scenario: SCENARIO,
      name: "Method",
      value:
        "a fake shell answers at once, so only the page is timed. Press → Listening on a Mac " +
        "(≤ 300 ms), release → text (≤ 800 ms), the mic permission prompt and on-device " +
        "recognition are a manual run on the bundled app",
    },
  ];
}
