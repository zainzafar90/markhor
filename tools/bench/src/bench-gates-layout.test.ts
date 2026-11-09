import assert from "node:assert/strict";
import { test } from "node:test";

import { PANEL_COLUMN_MIN_PX } from "../../../apps/web/src/shell/use-shell-width.ts";
import { layoutGates } from "./bench-gates-layout.ts";
import { sweepWidths, type ResizeSweepResult, type SweepStep } from "./scenario-resize-sweep.ts";

function goodSteps(): SweepStep[] {
  return sweepWidths().map((width) => {
    const column = width >= PANEL_COLUMN_MIN_PX;

    return { width, pane: column ? "column" : "sheet", chatPx: column ? 600 : 700 };
  });
}

function sweep(steps: SweepStep[]): ResizeSweepResult {
  return {
    steps,
    frames: 10,
    framesOffBottom: 0,
    worstGapPx: 0,
    gapAfterPx: 0,
    boxFrames: 10,
    worstSettleRun: 0,
    lateMoves: [],
    panelOpenMs: [10],
    tasks: { count: 5, overFrame: 0, worstMs: 4, worstParts: [], heaviestMs: [] },
    hold: { driftPx: 0, frames: 5, gapAfterPx: 50 },
    shorterGapPx: 0,
  };
}

function widthGate(steps: SweepStep[]) {
  const [gate] = layoutGates(sweep(steps));

  assert.ok(gate);
  return gate;
}

test("a sweep that follows the width lines passes the chat width gate", () => {
  assert.equal(widthGate(goodSteps()).pass, true);
});

test("a chat with zero or unreadable width fails, even beside a sheet", () => {
  for (const chatPx of [0, Number.NaN]) {
    const steps = goodSteps().map((step) => (step.pane === "sheet" ? { ...step, chatPx } : step));

    assert.equal(widthGate(steps).pass, false, String(chatPx));
  }
});

test("column steps with an unreadable chat width fail instead of reporting Infinity", () => {
  const steps = goodSteps().map((step) => ({ ...step, chatPx: Number.NaN }));
  const gate = widthGate(steps);

  assert.equal(gate.pass, false);
  assert.doesNotMatch(gate.measured, /Infinity/);
});

test("a sweep with no column step cannot pass, so the column leg cannot be skipped", () => {
  const steps = goodSteps().map((step) => ({ ...step, pane: "sheet" as const }));

  assert.equal(widthGate(steps).pass, false);
});

test("a sheet at a width that should hold a column, or the reverse, fails", () => {
  const narrowest = Math.min(
    ...goodSteps()
      .filter((step) => step.width >= PANEL_COLUMN_MIN_PX)
      .map((step) => step.width),
  );
  const wrongSheet = goodSteps().map((step) =>
    step.width === narrowest ? { ...step, pane: "sheet" as const } : step,
  );
  const wrongColumn = goodSteps().map((step) =>
    step.width < PANEL_COLUMN_MIN_PX ? { ...step, pane: "column" as const } : step,
  );

  assert.equal(widthGate(wrongSheet).pass, false);
  assert.equal(widthGate(wrongColumn).pass, false);
});
