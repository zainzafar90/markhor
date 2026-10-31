import { atMost, once, onceWithin, type Gate } from "./bench-gate-builders.ts";
import type { Note } from "./bench-notes.ts";
import { percentile } from "./bench-stats.ts";
import { DRAFT_SAVE_MS } from "../../../apps/web/src/pull-requests/write/pr-draft-model.ts";
import type { DraftSaves } from "./scenario-pr-review-client.ts";
import type { PrReviewResult } from "./scenario-pr-review.ts";

const POST_MS = 1_200;
const DRAFT_PUT_MS = 50;
const HANDOFF_MS = 50;

export type PrReviewMeasured = {
  server: PrReviewResult;
  saves: DraftSaves;
  handoff: number[] | null;
};

/* S30 from the wave 4 PR review spec; server side, engine-free */
export function prReviewGates(result: PrReviewMeasured): Gate[] {
  const { server, saves } = result;
  const spaced = saves.saves <= 1 || saves.minGapMs >= DRAFT_SAVE_MS;
  const gates: Gate[] = [
    onceWithin(
      "S30",
      "Post to shown, fake gh with 300 ms latency, server side",
      server.postToShownMs,
      POST_MS,
      "posts",
    ),
    onceWithin("S30", "Draft save, server side", server.draftPutMs, DRAFT_PUT_MS, "saves"),
    once(
      "S30",
      "Draft saves from typing, client timer",
      `≤ 1 write per ${DRAFT_SAVE_MS / 1_000} s`,
      `${saves.saves} saves in ${saves.seconds.toFixed(1)} s`,
      saves.saves,
      spaced && saves.saves <= Math.ceil(saves.seconds / (DRAFT_SAVE_MS / 1_000)),
    ),
    once(
      "S30",
      "gh calls with no PR pane open",
      "0 gh calls",
      `${server.idleCalls} calls in ${server.idleSeconds} s`,
      server.idleCalls,
      atMost(server.idleCalls, 0),
    ),
  ];

  if (result.handoff !== null) {
    gates.push(
      onceWithin("S30", "Hand-off staged, 20 threads", result.handoff, HANDOFF_MS, "stagings"),
    );
  }

  return gates;
}

export function prReviewNotes(result: PrReviewMeasured): Note[] {
  const notes: Note[] = [
    {
      scenario: "S30",
      name: "Writes per post",
      value: `${result.server.writeCalls} gh write calls for ${result.server.postToShownMs.length} posts`,
    },
    {
      scenario: "S30",
      name: "Not measured here",
      value:
        "click Post to the comment drawn (browser) and timers with no pane open; the fake gh's thread file is static, so shown means the next detail read answered",
    },
    {
      scenario: "S30",
      name: "Write call alone p95",
      value: `${percentile(result.server.writeOnlyMs, 0.95).toFixed(0)} ms`,
    },
    {
      scenario: "S30",
      name: "Post to shown p95",
      value: `${percentile(result.server.postToShownMs, 0.95).toFixed(0)} ms`,
    },
  ];

  if (result.handoff === null) {
    notes.push({
      scenario: "S30",
      name: "Hand-off staging",
      value: "hand-off builder not measured: pr-handoff-bench.ts (stageTwentyThreads) is absent",
    });
  }

  return notes;
}
