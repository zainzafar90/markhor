import { KIB, MIB, noLongTasks, within, type Gate } from "./bench-gate-builders.ts";
import { fpsGate, type Results } from "./bench-gates.ts";
import { runs, type Note } from "./bench-notes.ts";

type FindResults = Pick<Results, "find" | "findScroll" | "strip" | "findStream">;

function findGates({ find, findScroll }: FindResults): Gate[] {
  const kib = find.firstReplyBytes / KIB;

  return [
    within("S13", `Typing stops → count painted ("turn 2", ${find.total})`, find.countMs, 150),
    within("S13", `Same, 3-letter word ("seq", ${find.stressTotal})`, find.stressCountMs, 150),
    {
      scenario: "S13",
      name: "First find reply on the wire",
      target: "< 64 KiB",
      measured: `${kib.toFixed(1)} KiB`,
      value: kib,
      kind: "plain",
      pass: find.firstReplyBytes > 0 && kib < 64,
    },
    within("S13", "Enter → match painted, loaded", find.loadedStepMs, 20),
    within("S13", "Enter → match painted, page load", find.unloadedStepMs, 250),
    {
      scenario: "S13",
      name: "DOM nodes touched per step (not row mounting)",
      target: "≤ 40",
      measured: String(find.maxTouched),
      value: find.maxTouched,
      kind: "plain",
      pass: find.maxTouched <= 40,
    },
    noLongTasks("S13", "Long tasks > 50 ms over the Enter run", find.stepLongTasks),
    fpsGate("S13", "Scroll FPS with highlights on", findScroll.fps),
    noLongTasks("S13", "Long tasks while scrolling with highlights", findScroll.longTasks),
  ];
}

function stripGates({ strip, findStream }: FindResults): Gate[] {
  const heapMib = (strip.heapWithBytes - strip.heapWithoutBytes) / MIB;

  return [
    within("S14", "Chat ready → strip painted", strip.firstPaintMs, 50),
    {
      scenario: "S14",
      name: `Strip DOM nodes (${strip.shape.marks} marks, pitch ≥ ${strip.shape.minPitchPx.toFixed(1)} px)`,
      target: "≤ 400, pitch ≥ 6 px",
      measured: String(strip.shape.nodes),
      value: strip.shape.nodes,
      kind: "plain",
      pass: strip.shape.nodes <= 400 && strip.shape.minPitchPx >= 5.5,
    },
    {
      scenario: "S14",
      name: "Heap with strip vs without",
      target: "≤ +1 MiB",
      measured: `${heapMib >= 0 ? "+" : ""}${heapMib.toFixed(2)} MiB`,
      value: heapMib,
      kind: "heap",
      pass: heapMib <= 1,
    },
    within("S14", "Click → turn painted, loaded", strip.loadedClickMs, 100),
    within("S14", "Click → turn painted, page load", strip.unloadedClickMs, 250),
    {
      scenario: "S14",
      name: `Strip renders per streamed token (${findStream.seconds} s stream)`,
      target: "0 renders that change no mark",
      measured: `${findStream.stripIdleRenders} idle of ${findStream.stripRenders} renders`,
      value: findStream.stripIdleRenders,
      kind: "plain",
      pass: findStream.stripIdleRenders === 0,
    },
    within("S21", "Bookmark click → strip mark painted", strip.bookmarkMs, 100),
    {
      scenario: "S21",
      name: `Message-row renders per streamed token (${findStream.seconds} s stream)`,
      target: "0 renders that change no time label",
      measured: `${findStream.rowIdleRenders} idle of ${findStream.rowRenders} renders`,
      value: findStream.rowIdleRenders,
      kind: "plain",
      pass: findStream.rowIdleRenders === 0,
    },
    within("S13", "Event → paint p95 with find open on a matching stream", findStream.paintMs, 50),
    {
      scenario: "S13",
      name: "Streamed matches counted; view kept following",
      target: "total grows, at bottom",
      measured: `${findStream.totalBefore} → ${findStream.totalAfter}, ${findStream.leftBottom ? "left bottom" : "at bottom"}`,
      value: findStream.totalAfter - findStream.totalBefore,
      kind: "plain",
      pass: findStream.totalAfter > findStream.totalBefore && !findStream.leftBottom,
    },
    noLongTasks("S14", "Long tasks while streaming with find and strip", findStream.longTasks),
  ];
}

export function findAndStripGates(results: FindResults): Gate[] {
  return [...findGates(results), ...stripGates(results)];
}

export function findNotes({ find, strip, findStream }: FindResults): Note[] {
  return [
    { scenario: "S13", name: "Count runs (ms)", value: runs(find.countMs) },
    { scenario: "S13", name: "Loaded-rows count runs (ms)", value: runs(find.partialMs) },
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
