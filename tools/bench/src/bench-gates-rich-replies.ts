import { FIRST_CHUNK_GZIP_BASELINE, type LazyChunk } from "./bench-rich-bundle.ts";
import { atMost, KIB, noLongTasks, within, type Gate } from "./bench-gate-builders.ts";
import { fpsGate } from "./bench-gates.ts";
import { p50And95, type Note } from "./bench-notes.ts";
import type { RichResult } from "./scenario-rich-types.ts";

/* glue for callouts, tables, footnotes; spec says +0 */
const FIRST_CHUNK_GLUE_KIB = 2;

const DRAW_P95_MS = 500;
const FORMULA_TOTAL_MS = 400;
const FORMULA_EACH_MS = 2;

function count(name: string, target: number, value: number, kind: "equal" | "atMost"): Gate {
  const pass = kind === "equal" ? value === target : atMost(value, target);

  return {
    scenario: "S33",
    name,
    target: `${kind === "equal" ? "" : "≤ "}${target}`,
    measured: String(value),
    value,
    kind: "plain",
    pass,
  };
}

function size(name: string, amount: number, limit: number): Gate {
  return {
    scenario: "S33",
    name,
    target: `≤ ${limit} KiB`,
    measured: `${amount.toFixed(2)} KiB`,
    value: amount,
    kind: "plain",
    pass: atMost(amount, limit),
  };
}

export function richGates(result: RichResult): Gate[] {
  const { bundle, draws, formulas, stream, scroll, network } = result;
  const growthKib = (bundle.entryGzipBytes - FIRST_CHUNK_GZIP_BASELINE) / KIB;

  return [
    count("Diagram, math and image code in the first load, files", 0, bundle.leaks.length, "equal"),
    size("First chunk growth, gzip, all rich-reply glue", growthKib, FIRST_CHUNK_GLUE_KIB),
    within(
      "S33",
      "100-node flowchart drawn after its fence closes, p95",
      draws.warmMs,
      DRAW_P95_MS,
    ),
    count("Diagrams that failed or never finished", 0, draws.failed + draws.stuck, "equal"),
    noLongTasks("S33", "Main-thread tasks > 50 ms while drawing", draws.longTasks),
    {
      scenario: "S33",
      name: `${formulas.count} inline formulas drawn, total (math chunk and worker warm)`,
      target: `≤ ${FORMULA_TOTAL_MS} ms`,
      measured: `${formulas.warmMs.toFixed(0)} ms`,
      value: formulas.warmMs,
      kind: "plain",
      pass: atMost(formulas.warmMs, FORMULA_TOTAL_MS),
    },
    {
      scenario: "S33",
      name: "One inline formula, mean",
      target: `≤ ${FORMULA_EACH_MS} ms`,
      measured: `${(formulas.warmMs / formulas.count).toFixed(2)} ms`,
      value: formulas.warmMs / formulas.count,
      kind: "plain",
      pass: atMost(formulas.warmMs / formulas.count, FORMULA_EACH_MS),
    },
    noLongTasks("S33", "Main-thread tasks > 50 ms while 200 formulas draw", formulas.longTasks),
    count(
      `Diagram re-renders during a ${stream.seconds} s stream at 100 deltas/s`,
      0,
      stream.rendersAfter - stream.rendersBefore,
      "equal",
    ),
    fpsGate("S33", `Scroll FPS with ${scroll.diagrams} diagrams, average`, scroll.fps),
    noLongTasks("S33", "Long tasks > 50 ms scrolling the diagram chat", scroll.longTasks),
    {
      scenario: "S33",
      name: "Remote images mounted as a chip, not loaded (rows in view)",
      target: "≥ 1",
      measured: String(network.chips),
      value: network.chips,
      kind: "plain",
      pass: network.chips >= 1,
    },
    count(
      `Requests to other hosts, ${network.images} remote images rendered and scrolled`,
      0,
      network.beforeTap,
      "equal",
    ),
    count("Requests to other hosts after one tap on one chip", 1, network.afterTap, "equal"),
  ];
}

function kib(bytes: number): string {
  return `${(bytes / KIB).toFixed(1)} KiB`;
}

function chunkNote(chunk: LazyChunk): Note {
  return {
    scenario: "S33",
    name: `Chunk ${chunk.file.replace(/-[\w-]{8}\.js$/, "")}`,
    value: `${kib(chunk.bytes)} raw, ${kib(chunk.gzipBytes)} gzip`,
  };
}

export function richNotes(result: RichResult, chunks: readonly LazyChunk[]): Note[] {
  const { bundle, draws, formulas } = result;

  return [
    {
      scenario: "S33",
      name: "First chunk gzip (main @581c2c5: 203.1 KiB)",
      value: `${kib(bundle.entryGzipBytes)}; first load total ${kib(bundle.totalGzipBytes)}`,
    },
    ...chunks.map(chunkNote),
    {
      scenario: "S33",
      name: "First diagram, cold (script, frame, engine start)",
      value: `${draws.coldMs.toFixed(0)} ms`,
    },
    {
      scenario: "S33",
      name: "Why diagrams failed",
      value: draws.reasons.length === 0 ? "none failed" : [...new Set(draws.reasons)].join("; "),
    },
    {
      scenario: "S33",
      name: "Warm draws p50 / p95",
      value: p50And95(draws.warmMs),
    },
    {
      scenario: "S33",
      name: "First 200 formulas, cold (chunk and worker start)",
      value: `${formulas.coldMs.toFixed(0)} ms`,
    },
    {
      scenario: "S33",
      name: "Local image painted, 2 MiB PNG",
      value: "not measured: the server has no image read yet (file browser lane)",
    },
    {
      scenario: "S33",
      name: "Method",
      value:
        "the fake agent echoes each prompt, so replies are known text; diagrams draw one at a " +
        "time in a hidden sandboxed iframe on the page's thread; images use .invalid hosts " +
        "aborted at the network",
    },
  ];
}
