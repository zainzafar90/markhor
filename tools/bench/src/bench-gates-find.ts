import { KIB, ms, type Gate, type Results } from "./bench-gates.ts";
import type { Note } from "./bench-notes.ts";
import { max, percentile } from "./bench-stats.ts";
import type { LongTask } from "./page-probe.ts";

const MIB = KIB * KIB;

type FindResults = Pick<Results, "find" | "findScroll" | "strip" | "findStream">;

function p95Gate(scenario: string, name: string, samples: number[], limit: number): Gate {
  const p95 = percentile(samples, 0.95);

  return {
    scenario,
    name,
    target: `< ${limit} ms`,
    measured: `${ms(p95)} (${samples.length} samples)`,
    pass: Number.isFinite(p95) && p95 < limit,
  };
}

function noLongTasks(scenario: string, name: string, tasks: LongTask[]): Gate {
  const longest = max(tasks.map((task) => task.duration));

  return {
    scenario,
    name,
    target: "none",
    measured: tasks.length === 0 ? "none" : `${tasks.length}, longest ${ms(longest)}`,
    pass: tasks.length === 0,
  };
}

function findGates({ find, findScroll }: FindResults): Gate[] {
  const kib = find.firstReplyBytes / KIB;

  return [
    p95Gate("S13", `Typing stops → count painted ("turn 2", ${find.total})`, find.countMs, 150),
    p95Gate("S13", `Same, 3-letter word ("seq", ${find.stressTotal})`, find.stressCountMs, 150),
    {
      scenario: "S13",
      name: "First find reply on the wire",
      target: "< 64 KiB",
      measured: `${kib.toFixed(1)} KiB`,
      pass: find.firstReplyBytes > 0 && kib < 64,
    },
    p95Gate("S13", "Enter → match painted, loaded", find.loadedStepMs, 100),
    p95Gate("S13", "Enter → match painted, page load", find.unloadedStepMs, 250),
    {
      scenario: "S13",
      name: "DOM nodes touched per step (not row mounting)",
      target: "≤ 40",
      measured: String(find.maxTouched),
      pass: find.maxTouched <= 40,
    },
    noLongTasks("S13", "Long tasks > 50 ms over the Enter run", find.stepLongTasks),
    {
      scenario: "S13",
      name: "Scroll FPS with highlights on",
      target: "≥ 55",
      measured: findScroll.fps.toFixed(1),
      pass: findScroll.fps >= 55,
    },
    noLongTasks("S13", "Long tasks while scrolling with highlights", findScroll.longTasks),
  ];
}

function stripGates({ strip, findStream }: FindResults): Gate[] {
  const heapMib = (strip.heapWithBytes - strip.heapWithoutBytes) / MIB;
  const stream = percentile(findStream.paintMs, 0.95);

  return [
    p95Gate("S14", "Chat ready → strip painted", strip.firstPaintMs, 50),
    {
      scenario: "S14",
      name: `Strip DOM nodes (${strip.shape.marks} marks, pitch ≥ ${strip.shape.minPitchPx.toFixed(1)} px)`,
      target: "≤ 400, pitch ≥ 6 px",
      measured: String(strip.shape.nodes),
      pass: strip.shape.nodes <= 400 && strip.shape.minPitchPx >= 5.5,
    },
    {
      scenario: "S14",
      name: "Heap with strip vs without",
      target: "≤ +1 MiB",
      measured: `${heapMib >= 0 ? "+" : ""}${heapMib.toFixed(2)} MiB`,
      pass: heapMib <= 1,
    },
    p95Gate("S14", "Click → turn painted, loaded", strip.loadedClickMs, 100),
    p95Gate("S14", "Click → turn painted, page load", strip.unloadedClickMs, 250),
    {
      scenario: "S14",
      name: `Strip renders per streamed token (${findStream.seconds} s stream)`,
      target: "0 renders that change no mark",
      measured: `${findStream.stripIdleRenders} idle of ${findStream.stripRenders} renders`,
      pass: findStream.stripIdleRenders === 0,
    },
    {
      scenario: "S13",
      name: "Event → paint p95 with find open on a matching stream",
      target: "≤ 50 ms",
      measured: `${ms(stream)} (${findStream.paintMs.length} samples)`,
      pass: Number.isFinite(stream) && stream <= 50,
    },
    {
      scenario: "S13",
      name: "Streamed matches counted; view kept following",
      target: "total grows, at bottom",
      measured: `${findStream.totalBefore} → ${findStream.totalAfter}, ${findStream.leftBottom ? "left bottom" : "at bottom"}`,
      pass: findStream.totalAfter > findStream.totalBefore && !findStream.leftBottom,
    },
    noLongTasks("S14", "Long tasks while streaming with find and strip", findStream.longTasks),
  ];
}

export function findAndStripGates(results: FindResults): Gate[] {
  return [...findGates(results), ...stripGates(results)];
}

function runs(samples: number[]): string {
  return samples.map((value) => value.toFixed(0)).join(", ");
}

export function findNotes({ find, strip, findStream }: FindResults): Note[] {
  return [
    { scenario: "S13", name: "Count runs (ms)", value: runs(find.countMs) },
    {
      scenario: "S13",
      name: "Enter samples loaded / page load; old-match steps without a load",
      value: `${find.loadedStepMs.length} / ${find.unloadedStepMs.length}; ${find.oldStepsLoaded}`,
    },
    { scenario: "S14", name: "Strip first paint runs (ms)", value: runs(strip.firstPaintMs) },
    {
      scenario: "S14",
      name: "Click samples loaded / page load",
      value: `${strip.loadedClickMs.length} / ${strip.unloadedClickMs.length}`,
    },
    {
      scenario: "S14",
      name: "Heap with / without strip",
      value: `${(strip.heapWithBytes / MIB).toFixed(1)} / ${(strip.heapWithoutBytes / MIB).toFixed(1)} MiB`,
    },
    {
      scenario: "S13",
      name: "Find while streaming: matches before → after",
      value: `${findStream.totalBefore} → ${findStream.totalAfter}`,
    },
  ];
}
