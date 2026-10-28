import { PANEL_COLUMN_MIN_PX } from "../../../apps/web/src/shell/use-shell-width.ts";
import type { Gate } from "./bench-gate-builders.ts";
import type { Note } from "./bench-notes.ts";
import { max } from "./bench-stats.ts";
import type { ResizeSweepResult, SweepStep } from "./scenario-resize-sweep.ts";

const CHAT_FLOOR_PX = 480;
const FRAME_MS = 16;
const PANEL_OPEN_MS = 100;
const ANCHOR_DRIFT_PX = 1;

type WidthReading = { squeezed: number; unusable: number; wrongMode: number; columns: number };

function usable(step: SweepStep): boolean {
  return Number.isFinite(step.chatPx) && step.chatPx > 0;
}

/* a column from PANEL_COLUMN_MIN_PX up, a sheet below; a chat must have a real width */
function readWidths(steps: readonly SweepStep[]): WidthReading {
  const columns = steps.filter((step) => step.pane === "column");

  return {
    /* NaN is not under the floor by comparison, so it is counted as unusable instead */
    squeezed: columns.filter((step) => usable(step) && step.chatPx < CHAT_FLOOR_PX).length,
    unusable: steps.filter((step) => !usable(step)).length,
    wrongMode: steps.filter(
      (step) => step.pane !== (step.width >= PANEL_COLUMN_MIN_PX ? "column" : "sheet"),
    ).length,
    columns: columns.length,
  };
}

/* S17: the chat keeps its floor and the bottom while the window narrows */
export function layoutGates(sweep: ResizeSweepResult): Gate[] {
  const widths = readWidths(sweep.steps);
  const narrowest = Math.min(
    ...sweep.steps.filter((step) => step.pane === "column").map((step) => step.chatPx),
  );
  const slowestOpen = max(sweep.panelOpenMs);

  return [
    {
      scenario: "S17",
      name: "Chat column with the panel open, 1400 to 700 px",
      target: `a column from ${PANEL_COLUMN_MIN_PX} px up with the chat ≥ ${CHAT_FLOOR_PX} px, else a sheet`,
      measured:
        `${widths.squeezed} of ${sweep.steps.length} squeezed, ${widths.unusable} with no usable chat, ` +
        `${widths.wrongMode} in the wrong mode, narrowest beside a column ${Number.isFinite(narrowest) ? `${narrowest} px` : "none"}`,
      value: widths.squeezed + widths.unusable + widths.wrongMode,
      kind: "plain",
      pass:
        sweep.steps.length > 0 &&
        widths.columns > 0 &&
        widths.squeezed === 0 &&
        widths.unusable === 0 &&
        widths.wrongMode === 0,
    },
    {
      scenario: "S17",
      name: "Frames off the bottom while following a stream through the sweep",
      target: "0, gap ≤ 2 px after",
      measured:
        `${sweep.framesOffBottom} of ${sweep.frames} (worst ${sweep.worstGapPx} px), ` +
        `gap after ${sweep.gapAfterPx} px`,
      value: sweep.framesOffBottom,
      kind: "plain",
      pass: sweep.frames > 0 && sweep.framesOffBottom === 0 && sweep.gapAfterPx <= 2,
    },
    {
      scenario: "S17",
      name: "Pinned and idle, the window gets shorter: stays at the bottom",
      target: "worst gap ≤ 2 px",
      measured: `${sweep.shorterGapPx} px`,
      value: sweep.shorterGapPx,
      kind: "plain",
      pass: sweep.shorterGapPx <= 2,
    },
    {
      scenario: "S17",
      name: "Scrolled up, widening 700 to 1400 px: a visible row holds its place",
      target: `≤ ${ANCHOR_DRIFT_PX} px drift, not pulled back to the bottom`,
      measured:
        `${sweep.hold.driftPx} px over ${sweep.hold.frames} frames, ` +
        `gap after ${sweep.hold.gapAfterPx} px`,
      value: sweep.hold.driftPx,
      kind: "plain",
      pass: sweep.hold.driftPx <= ANCHOR_DRIFT_PX && sweep.hold.gapAfterPx > 2,
    },
    {
      scenario: "S17",
      name: "Shell boxes settle in the frame of each resize",
      target: "longest run of moving frames ≤ 1",
      measured: `${sweep.worstSettleRun} (${sweep.boxFrames} frames)`,
      value: sweep.worstSettleRun,
      kind: "plain",
      pass: sweep.boxFrames > 0 && sweep.worstSettleRun <= 1,
    },
    {
      scenario: "S17",
      name: "Main-thread task through the sweep (Chromium trace)",
      target: `≤ ${FRAME_MS} ms`,
      measured:
        `worst ${sweep.tasks.worstMs.toFixed(1)} ms, ${sweep.tasks.overFrame} over ` +
        `of ${sweep.tasks.count}`,
      value: sweep.tasks.worstMs,
      kind: "trace",
      pass: sweep.tasks.count > 0 && sweep.tasks.worstMs <= FRAME_MS,
    },
    {
      scenario: "S17",
      name: "Panel open to first paint",
      target: `≤ ${PANEL_OPEN_MS} ms`,
      measured: `worst ${slowestOpen.toFixed(1)} ms of ${sweep.panelOpenMs.length}`,
      value: slowestOpen,
      kind: "timing",
      pass: sweep.panelOpenMs.length > 0 && slowestOpen <= PANEL_OPEN_MS,
    },
  ];
}

/* what the old bench:layout printed */
export function layoutNotes(sweep: ResizeSweepResult): Note[] {
  const steps = sweep.steps.map((step) => `${step.width}:${step.pane}:${step.chatPx}`);

  return [
    {
      scenario: "S17",
      name: "Boxes still moving late in a resize",
      value: sweep.lateMoves.join("; "),
    },
    { scenario: "S17", name: "Parts of the worst task", value: sweep.tasks.worstParts.join(", ") },
    { scenario: "S17", name: "Steps, width:pane:chat px", value: steps.join(" ") },
  ];
}
