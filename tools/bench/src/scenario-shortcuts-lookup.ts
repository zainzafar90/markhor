import { defaultBindings } from "../../../apps/web/src/shortcuts/shortcut-actions.ts";
import type { Combo } from "../../../apps/web/src/shortcuts/shortcut-combo.ts";
import { findAction, type MatchEvent } from "../../../apps/web/src/shortcuts/shortcut-match.ts";

const BINDINGS = 40;
const PER_BATCH = 500;
const WARMUP_BATCHES = 20;

export type LookupResult = {
  bindings: number;
  /* one number per batch: ms for one lookup */
  perLookupMs: number[];
  hits: number;
  misses: number;
};

const NONE = { ctrlKey: false, metaKey: false, altKey: false, shiftKey: false };

/* typing, bound keys, a key near the end of the list and a miss with a modifier */
const EVENTS: readonly MatchEvent[] = [
  { ...NONE, key: "e", code: "KeyE" },
  { ...NONE, key: "k", code: "KeyK", metaKey: true },
  { ...NONE, key: "Enter", code: "Enter", metaKey: true },
  { ...NONE, key: "Tab", code: "Tab", ctrlKey: true },
  { ...NONE, key: "y", code: "KeyY", metaKey: true },
  { ...NONE, key: "Z", code: "KeyZ", ctrlKey: true, altKey: true },
];

/* the registry's own defaults, padded to the spec's 40 */
function fortyBindings(): Map<string, Combo | null> {
  const bindings = new Map<string, Combo | null>(defaultBindings("mac"));
  const spare = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";

  for (let at = 0; bindings.size < BINDINGS; at += 1) {
    bindings.set(`spare.${at}`, {
      ctrl: true,
      alt: true,
      shift: false,
      meta: false,
      key: spare.charAt(at),
    });
  }

  return bindings;
}

function batch(bindings: ReadonlyMap<string, Combo | null>): { ms: number; hits: number } {
  let hits = 0;
  const start = performance.now();

  for (let at = 0; at < PER_BATCH; at += 1) {
    const event = EVENTS[at % EVENTS.length];

    if (event !== undefined && findAction(event, bindings) !== null) {
      hits += 1;
    }
  }

  return { ms: performance.now() - start, hits };
}

/* S54: the keydown lookup, run in node; the engine is the same V8 */
export function runShortcutLookup(batches: number): LookupResult {
  const bindings = fortyBindings();

  for (let at = 0; at < WARMUP_BATCHES; at += 1) {
    batch(bindings);
  }

  const perLookupMs: number[] = [];
  let hits = 0;

  for (let at = 0; at < batches; at += 1) {
    const done = batch(bindings);

    perLookupMs.push(done.ms / PER_BATCH);
    hits += done.hits;
  }

  return {
    bindings: bindings.size,
    perLookupMs,
    hits,
    misses: batches * PER_BATCH - hits,
  };
}
