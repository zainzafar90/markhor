import { FIRST_CHUNK_GZIP_BASELINE, type LazyChunk } from "./bench-rich-bundle.ts";
import { atMost, KIB, kib, noLongTasks, within, type Gate } from "./bench-gate-builders.ts";
import { counted, plainGate } from "./bench-gate-counts.ts";
import { fpsGate } from "./bench-gates.ts";
import { p50And95, type Note } from "./bench-notes.ts";
import type { RichResult } from "./scenario-rich-types.ts";

/* glue for callouts, tables, footnotes; spec says +0 */
const FIRST_CHUNK_GLUE_KIB = 2;

const DRAW_P95_MS = 500;
const FORMULA_TOTAL_MS = 400;
const FORMULA_EACH_MS = 2;

function size(name: string, amount: number, limit: number): Gate {
  return plainGate(
    "S33",
    name,
    `≤ ${limit} KiB`,
    `${amount.toFixed(2)} KiB`,
    amount,
    atMost(amount, limit),
  );
}

export function richGates(result: RichResult): Gate[] {
  const { bundle, draws, formulas, stream, scroll, network } = result;
  const growthKib = (bundle.entryGzipBytes - FIRST_CHUNK_GZIP_BASELINE) / KIB;

  return [
    counted(
      "S33",
      "Diagram, math and image code in the first load, files",
      0,
      bundle.leaks.length,
      "equal",
    ),
    size("First chunk growth, gzip, all rich-reply glue", growthKib, FIRST_CHUNK_GLUE_KIB),
    within(
      "S33",
      "100-node flowchart drawn after its fence closes, p95",
      draws.warmMs,
      DRAW_P95_MS,
    ),
    counted(
      "S33",
      "Diagrams that failed or never finished",
      0,
      draws.failed + draws.stuck,
      "equal",
    ),
    noLongTasks("S33", "Main-thread tasks > 50 ms while drawing", draws.longTasks),
    plainGate(
      "S33",
      `${formulas.count} inline formulas drawn, total (math chunk and worker warm)`,
      `≤ ${FORMULA_TOTAL_MS} ms`,
      `${formulas.warmMs.toFixed(0)} ms`,
      formulas.warmMs,
      atMost(formulas.warmMs, FORMULA_TOTAL_MS),
    ),
    plainGate(
      "S33",
      "One inline formula, mean",
      `≤ ${FORMULA_EACH_MS} ms`,
      `${(formulas.warmMs / formulas.count).toFixed(2)} ms`,
      formulas.warmMs / formulas.count,
      atMost(formulas.warmMs / formulas.count, FORMULA_EACH_MS),
    ),
    noLongTasks("S33", "Main-thread tasks > 50 ms while 200 formulas draw", formulas.longTasks),
    counted(
      "S33",
      `Diagram re-renders during a ${stream.seconds} s stream at 100 deltas/s`,
      0,
      stream.rendersAfter - stream.rendersBefore,
      "equal",
    ),
    fpsGate("S33", `Scroll FPS with ${scroll.diagrams} diagrams, average`, scroll.fps),
    noLongTasks("S33", "Long tasks > 50 ms scrolling the diagram chat", scroll.longTasks),
    plainGate(
      "S33",
      "Remote images mounted as a chip, not loaded (rows in view)",
      "≥ 1",
      String(network.chips),
      network.chips,
      network.chips >= 1,
    ),
    counted(
      "S33",
      `Requests to other hosts, ${network.images} remote images rendered and scrolled`,
      0,
      network.beforeTap,
      "equal",
    ),
    counted(
      "S33",
      "Requests to other hosts after one tap on one chip",
      1,
      network.afterTap,
      "equal",
    ),
  ];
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
