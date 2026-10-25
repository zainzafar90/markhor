import { atMost, ms, noLongTasks, within, type Gate } from "./bench-gate-builders.ts";
import type { Note } from "./bench-notes.ts";
import type { LongTask, ToolEvent } from "./page-probe.ts";

export type { ToolEvent };

const SCENARIO = "S28";
const RENDERS_PER_S = 4;
const LABELS_PER_S = 4;
const PAINT_MS = 50;
const LINE_ELEMENTS = 6;
const DERIVE_MS = 0.2;
const RELOAD_OFF_S = 2;

/* paintAt is null when the frame was never seen */
export type LabelWrite = { text: string; at: number; paintAt: number | null };

export type PassResult = {
  windowMs: number;
  labels: LabelWrite[];
  renders: Record<string, number>;
  longTasks: LongTask[];
  toolEvents: ToolEvent[];
};

export type ActivityResults = {
  collapsed: PassResult;
  expanded: PassResult;
  lineNodes: number;
  derive: { p95Ms: number; updates: number };
  reload: { shownSeconds: number; ageSeconds: number };
};

/* the most writes inside any window of one second */
export function maxPerSecond(times: readonly number[]): number {
  const sorted = times.toSorted((left, right) => left - right);
  let most = 0;
  let from = 0;

  sorted.forEach((time, at) => {
    while ((sorted[from] ?? 0) <= time - 1_000) {
      from += 1;
    }

    most = Math.max(most, at - from + 1);
  });

  return most;
}

function isRunning(label: LabelWrite | undefined): boolean {
  return label?.text.startsWith("Running") ?? false;
}

/* the app reads the stream before the probe's copy does */
const STREAM_SKEW_MS = 10;

/* result event to the paint of the label that replaced "Running" */
export function toolResultPaintMs(
  events: readonly ToolEvent[],
  labels: readonly LabelWrite[],
): number[] {
  return events
    .filter((event) => event.type === "run.tool_result")
    .flatMap((event) => {
      const at = labels.findIndex((label) => label.at >= event.at - STREAM_SKEW_MS);
      const next = labels[at];
      const replaced = at > 0 && isRunning(labels[at - 1]) && !isRunning(next);

      return replaced && next?.paintAt != null ? [next.paintAt - event.at] : [];
    });
}

function perSecond(pass: PassResult, name: string): number {
  return (pass.renders[name] ?? 0) / (pass.windowMs / 1_000);
}

function rate(scenario: string, name: string, value: number, limit: number): Gate {
  return {
    scenario,
    name,
    target: `≤ ${limit} per second`,
    measured: `${value.toFixed(2)} per second`,
    value,
    kind: "plain",
    pass: atMost(value, limit),
  };
}

function renderGates({ collapsed, expanded }: ActivityResults): Gate[] {
  const tail = Math.max(
    perSecond(collapsed, "activity-line"),
    perSecond(expanded, "activity-line"),
  );
  const labels = Math.max(
    maxPerSecond(collapsed.labels.map((label) => label.at)),
    maxPerSecond(expanded.labels.map((label) => label.at)),
  );

  return [
    rate(SCENARIO, "Tail renders while 100 thought deltas/s stream", tail, RENDERS_PER_S),
    rate(
      SCENARIO,
      "Panel renders while expanded and streaming",
      perSecond(expanded, "activity-panel"),
      RENDERS_PER_S,
    ),
    {
      ...rate(SCENARIO, "Label changes in any one second", labels, LABELS_PER_S),
      target: `≤ ${LABELS_PER_S}`,
    },
  ];
}

function liveness({ collapsed, expanded }: ActivityResults): Gate {
  const writes = Math.min(collapsed.labels.length, expanded.labels.length);

  return {
    scenario: SCENARIO,
    name: "Label written while the run streams (a dead line cannot pass)",
    target: "≥ 2 writes per pass",
    measured: `${collapsed.labels.length} collapsed, ${expanded.labels.length} expanded`,
    value: writes,
    kind: "plain",
    pass: writes >= 2,
  };
}

function paintGate({ collapsed, expanded }: ActivityResults): Gate {
  const samples = [
    ...toolResultPaintMs(collapsed.toolEvents, collapsed.labels),
    ...toolResultPaintMs(expanded.toolEvents, expanded.labels),
  ];

  return within(SCENARIO, "Tool result event to label painted", samples, PAINT_MS);
}

function shapeGates(results: ActivityResults): Gate[] {
  const { lineNodes, derive, reload } = results;
  const off = Math.abs(reload.shownSeconds - reload.ageSeconds);

  return [
    {
      scenario: SCENARIO,
      name: "Collapsed line DOM elements",
      target: `≤ ${LINE_ELEMENTS}`,
      measured: String(lineNodes),
      value: lineNodes,
      kind: "plain",
      pass: lineNodes > 0 && lineNodes <= LINE_ELEMENTS,
    },
    {
      scenario: SCENARIO,
      name: `Label derivation per update, 100 KB thought (p95 of ${derive.updates})`,
      target: `≤ ${DERIVE_MS} ms`,
      measured: ms(derive.p95Ms),
      value: derive.p95Ms,
      kind: "plain",
      pass: atMost(derive.p95Ms, DERIVE_MS),
    },
    {
      scenario: SCENARIO,
      name: "Elapsed after a reload mid-run, off from the run's age",
      target: `≤ ${RELOAD_OFF_S} s`,
      measured: `${reload.shownSeconds} s shown, ${reload.ageSeconds.toFixed(1)} s old`,
      value: off,
      kind: "plain",
      pass: atMost(off, RELOAD_OFF_S),
    },
  ];
}

export function activityGates(results: ActivityResults): Gate[] {
  return [
    liveness(results),
    ...renderGates(results),
    paintGate(results),
    ...shapeGates(results),
    noLongTasks(
      SCENARIO,
      "Long tasks > 50 ms while expanded and streaming",
      results.expanded.longTasks,
    ),
    noLongTasks(
      SCENARIO,
      "Long tasks > 50 ms while collapsed and streaming",
      results.collapsed.longTasks,
    ),
  ];
}

export function activityNotes({ collapsed, expanded }: ActivityResults): Note[] {
  return [
    {
      scenario: SCENARIO,
      name: "Label writes per pass (collapsed / expanded)",
      value: `${collapsed.labels.length} / ${expanded.labels.length}`,
    },
  ];
}
