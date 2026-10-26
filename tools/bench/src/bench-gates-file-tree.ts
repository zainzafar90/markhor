import { atMost, MIB, mib, timing, within, type Gate } from "./bench-gate-builders.ts";
import { p50And95, type Note } from "./bench-notes.ts";
import type { FileTreeResult } from "./scenario-file-tree.ts";

const BUILD_MS = 40;
const EXPAND_MS = 16;
const FILTER_MS = 30;
const TEXT_MS = 150;
const IMAGE_MS = 400;
const TREE_MIB = 8;

function countGate(name: string, value: number): Gate {
  return {
    scenario: "S31",
    name,
    target: "0",
    measured: String(value),
    value,
    kind: "plain",
    pass: value === 0,
  };
}

function buildGate(result: FileTreeResult): Gate {
  const built = result.buildMs;

  if (built === null) {
    return {
      scenario: "S31",
      name: "Build the tree from the listed paths",
      target: `≤ ${BUILD_MS} ms`,
      measured: "no measure entry",
      value: Number.POSITIVE_INFINITY,
      kind: "timing",
      pass: false,
    };
  }

  return timing(
    "S31",
    `Build the tree from ${result.listed.toLocaleString("en")} paths`,
    built,
    BUILD_MS,
  );
}

/* S31 from the wave 4 file browser spec */
export function fileTreeGates(result: FileTreeResult): Gate[] {
  const treeMib = result.treeBytes / MIB;

  return [
    buildGate(result),
    within("S31", "Click → 2,000-child folder painted p95", result.expandMs, EXPAND_MS),
    within(
      "S31",
      `Filter keystroke → rows painted p95, ${result.listed.toLocaleString("en")} paths`,
      result.filterMs,
      FILTER_MS,
    ),
    within("S31", "Click → 1 MiB text file painted p95", result.textMs, TEXT_MS),
    within("S31", "Click → 4 MiB PNG painted p95", result.imageMs, IMAGE_MS),
    {
      scenario: "S31",
      name: "JS heap added by opening the tab on the full list",
      target: `≤ ${TREE_MIB} MiB`,
      measured: mib(result.treeBytes),
      value: treeMib,
      kind: "heap",
      pass: atMost(treeMib, TREE_MIB),
    },
    countGate("File calls in 3 s with the tab never opened", result.idleCallsBefore),
    countGate("File calls in 3 s after the tab closed", result.idleCallsAfter),
    countGate("Tree timers started in 3 s after the tab closed", result.idleTimers),
  ];
}

export function fileTreeNotes(result: FileTreeResult): Note[] {
  return [
    {
      scenario: "S31",
      name: "Expand p50 / p95",
      value: p50And95(result.expandMs),
    },
    { scenario: "S31", name: "Filter keystroke p50 / p95", value: p50And95(result.filterMs) },
    { scenario: "S31", name: "Text click p50 / p95", value: p50And95(result.textMs) },
    { scenario: "S31", name: "PNG click p50 / p95", value: p50And95(result.imageMs) },
    {
      scenario: "S31",
      name: "Rows mounted with the full list (virtualised)",
      value: String(result.rowsMounted),
    },
    {
      scenario: "S31",
      name: "Method",
      value:
        "expand and filter: input to the painted frame, from the first frame (no vsync wait); text and image: input to the painted frame, vsync included. Files are served over loopback, not a LAN. Each text and image " +
        "sample opens a different file, so the client cache never answers. On WebKit the heap " +
        "gate reads WebContent footprint",
    },
  ];
}
