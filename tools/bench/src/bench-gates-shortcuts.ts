import { ACTIONS } from "../../../apps/web/src/shortcuts/shortcut-actions.ts";
import { KIB, atMost, ms, once, within, type Gate } from "./bench-gate-builders.ts";
import type { ChunkSizes } from "./bench-gate-counts.ts";
import { isolationVerdict, type Isolation } from "./bench-lazy-isolation.ts";
import { p50And95, type Note } from "./bench-notes.ts";
import type { LookupResult } from "./scenario-shortcuts-lookup.ts";
import type { ShortcutsPageResult } from "./scenario-shortcuts.ts";
import { percentile } from "./bench-stats.ts";

const SCENARIO = "S54";
const LOOKUP_MS = 0.05;
const OPEN_MS = 100;
const CHUNK_LIMIT_BYTES = 15 * KIB;

/* literals only the lazy Shortcuts page carries */
export const SHORTCUT_PAGE_MARKERS = [
  "Search by name, group or key",
  "Send in comment and edit boxes",
] as const;

export type ShortcutsMeasured = {
  lookup: LookupResult;
  page: ShortcutsPageResult;
  chunks: ChunkSizes;
  isolation: Isolation;
};

function check(name: string, ok: boolean, good: string, bad: string): Gate {
  return {
    scenario: SCENARIO,
    name,
    target: good,
    measured: ok ? good : bad,
    value: ok ? 1 : 0,
    kind: "check",
    pass: ok,
  };
}

/* S54 from the wave 6 shortcut editor spec */
export function shortcutsGates(measured: ShortcutsMeasured): Gate[] {
  const { lookup, page, chunks } = measured;
  const lookupP95 = percentile(lookup.perLookupMs, 0.95);
  const isolation = isolationVerdict(measured.isolation);

  return [
    once(
      SCENARIO,
      "Keydown lookup with 40 bindings p95",
      `≤ ${LOOKUP_MS} ms`,
      `${lookupP95.toFixed(4)} ms (${lookup.perLookupMs.length} batches, ${lookup.bindings} bindings)`,
      lookupP95,
      atMost(lookupP95, LOOKUP_MS),
    ),
    within(
      SCENARIO,
      "Settings → Shortcuts page open, click to painted list p95 (chunk already fetched)",
      page.warmOpenMs,
      OPEN_MS,
    ),
    check(
      "Every action has a row in the page",
      page.rows === ACTIONS.length,
      `${ACTIONS.length} rows`,
      `${page.rows} rows`,
    ),
    check("The page leaves no dialog behind when closed", page.closedClean, "closed", "left open"),
    once(
      SCENARIO,
      "Shortcuts page chunk, gzip",
      "≤ 15 KiB",
      `${(chunks.gzipBytes / KIB).toFixed(1)} KiB in ${chunks.files.length} files`,
      chunks.gzipBytes / KIB,
      atMost(chunks.gzipBytes, CHUNK_LIMIT_BYTES),
    ),
    check(
      "The shortcut page stays out of the first load",
      isolation.ok,
      "no page string in the entry or its preloads",
      isolation.said,
    ),
  ];
}

export function shortcutsNotes(measured: ShortcutsMeasured): Note[] {
  const { lookup, page } = measured;

  return [
    {
      scenario: SCENARIO,
      name: "Keydown lookup raw p50 / p95 per key",
      value: `${(percentile(lookup.perLookupMs, 0.5) * 1_000).toFixed(2)} / ${(percentile(lookup.perLookupMs, 0.95) * 1_000).toFixed(2)} µs`,
    },
    {
      scenario: SCENARIO,
      name: "Page open raw p50 / p95",
      value: p50And95(page.warmOpenMs),
    },
    {
      scenario: SCENARIO,
      name: "First page open, with the lazy chunk fetched",
      value: ms(page.coldOpenMs),
    },
    {
      scenario: SCENARIO,
      name: "Method",
      value:
        "the lookup runs in node on the registry's defaults padded to 40 bindings, over typing, " +
        "bound keys and misses. The page opens from the Settings button on the mock app, served by " +
        "the dev server (unminified, no release server), so open times are an upper bound. " +
        "The WKWebView pass-through of ⌘W, ⌘N and ⌘1…9 is a manual run on the bundled app",
    },
  ];
}
