import { atMost, within, type Gate } from "./bench-gate-builders.ts";
import { counted, plainGate } from "./bench-gate-counts.ts";
import { p50And95, type Note } from "./bench-notes.ts";
import type { ReplyCommentsResult } from "./scenario-reply-comments.ts";

const IDLE_EVENT_MS = 0.05;
const STREAM_MUTATIONS = 0;

const raw = (samples: ReplyCommentsResult["selection"]): number[] =>
  samples.map((sample) => sample.rawMs);
const aligned = (samples: ReplyCommentsResult["keys"]): number[] =>
  samples.map((sample) => sample.alignedMs);

/* S24 from the wave 3 reply comments spec */
export function replyCommentGates(result: ReplyCommentsResult): Gate[] {
  return [
    within(
      "S24",
      "Selection end → Comment button painted p95, 50k-block chat",
      raw(result.selection),
      50,
    ),
    plainGate(
      "S24",
      "One selectionchange outside a reply (caret in the composer)",
      `≤ ${IDLE_EVENT_MS} ms`,
      `${result.idleEventMs.toFixed(4)} ms`,
      result.idleEventMs,
      atMost(result.idleEventMs, IDLE_EVENT_MS),
    ),
    within(
      "S24",
      "Keystroke → paint p95, 20 comments in the tray (S11 path), frame-aligned",
      aligned(result.keys),
      16,
    ),
    counted(
      "S24",
      `Popover mounts or unmounts across a ${result.streamSeconds} s stream with a live selection`,
      STREAM_MUTATIONS,
      result.streamMutations,
      "atMost",
    ),
  ];
}

export function replyCommentNotes(result: ReplyCommentsResult): Note[] {
  return [
    {
      scenario: "S24",
      name: "Selection → button raw p50 / p95 (vsync wait included)",
      value: p50And95(raw(result.selection)),
    },
    {
      scenario: "S24",
      name: "Keystroke → paint raw p50 / p95, 20-comment tray",
      value: p50And95(result.keys.map((sample) => sample.rawMs)),
    },
    {
      scenario: "S24",
      name: "Method",
      value:
        "selection set in page (selectionchange path, no pointer); the stream gate scrolls up so " +
        "growth below does not move the selection. S2 and plain S11 are not re-run here",
    },
  ];
}
