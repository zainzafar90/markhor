import type { Run } from "./bench-composer.ts";
import { compareEngines, type EngineGates, type Row } from "./bench-engine-compare.ts";
import { ENGINE_LABEL, type Engine, type Outcome, type PerEngine } from "./bench-engine.ts";
import type { Note } from "./bench-notes.ts";

type EngineSide = { gates: EngineGates; notes: Note[]; results: object | null };

export type NoteRow = { scenario: string; name: string; chrome: string; webkit: string };

/* one engine's side of one run group */
export function sideOf(
  engine: Engine,
  requested: readonly Engine[],
  outcome: Outcome<Run> | undefined,
): EngineSide {
  if (!requested.includes(engine)) {
    return { gates: null, notes: [], results: null };
  }

  if (outcome === undefined || !outcome.ok) {
    return { gates: { error: outcome?.error ?? "not run" }, notes: [], results: null };
  }

  const run = outcome.value;

  return { gates: { gates: run.gates, own: run.own }, notes: run.notes, results: run.results };
}

function webkitValue(note: Note): string {
  return /\bheap\b/i.test(note.name)
    ? `${note.value} (WebContent footprint in Playwright WebKit: harness-inflated, not a gate)`
    : note.value;
}

/* notes pair by position; keep order identical */
export function pairNotes(chrome: readonly Note[], webkit: readonly Note[]): NoteRow[] {
  const length = Math.max(chrome.length, webkit.length);

  return Array.from({ length }, (_, index) => {
    const [left, right] = [chrome[index], webkit[index]];
    const named = left ?? right;

    return {
      scenario: named?.scenario ?? "",
      name: named?.name ?? "",
      chrome: left?.value ?? "—",
      webkit: right === undefined ? "—" : webkitValue(right),
    };
  });
}

type Compared = {
  rows: Row[];
  notes: NoteRow[];
  /* why an engine's group has no gates */
  failures: string[];
  results: Record<Engine, object[]>;
};

function record(compared: Compared, engine: Engine, side: EngineSide): void {
  if (side.gates !== null && "error" in side.gates) {
    compared.failures.push(`${ENGINE_LABEL[engine]}: ${side.gates.error}`);
  }

  if (side.results !== null) {
    compared.results[engine].push(side.results);
  }
}

/* groups pair separately; one failure costs its rows */
export function compareGroups(
  requested: readonly Engine[],
  groups: readonly PerEngine<Run>[],
): Compared {
  const compared: Compared = {
    rows: [],
    notes: [],
    failures: [],
    results: { chromium: [], webkit: [] },
  };

  for (const group of groups) {
    const chrome = sideOf("chromium", requested, group.get("chromium"));
    const webkit = sideOf("webkit", requested, group.get("webkit"));

    compared.rows.push(...compareEngines(chrome.gates, webkit.gates));
    compared.notes.push(...pairNotes(chrome.notes, webkit.notes));
    record(compared, "chromium", chrome);
    record(compared, "webkit", webkit);
  }

  return compared;
}
