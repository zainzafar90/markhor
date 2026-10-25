import { classifyGate, classifyOwn } from "./bench-engine-classes.ts";
import {
  judge,
  ratioOf,
  type Cell,
  type Judged,
  type Ran,
  type RowBase,
} from "./bench-engine-verdict.ts";
import type { Gate } from "./bench-gates.ts";

export type Row = RowBase & Judged;

/* one engine's gates, why it has none, or not run */
export type EngineGates = { gates: Gate[]; own: Gate[] } | { error: string } | null;

function cellOf(gate: Gate | undefined, missing: string): Cell {
  if (gate === undefined) {
    return { kind: "not measured", why: missing };
  }

  return { kind: "measured", measured: gate.measured, pass: gate.pass };
}

function rowOf(
  chrome: Gate | undefined,
  webkit: Gate | undefined,
  missing: [string, string],
  ran: Ran,
): Row {
  const gate = chrome ?? webkit;

  if (gate === undefined) {
    throw new Error("a comparison row needs at least one gate");
  }

  const classification = classifyGate(gate);
  const chromeCell = cellOf(chrome, missing[0]);
  const webkitCell: Cell =
    classification.class === "chrome-only"
      ? { kind: "n/a", why: "n/a on WebKit" }
      : cellOf(webkit, missing[1]);
  const base = {
    scenario: gate.scenario,
    name: gate.name,
    target: gate.target,
    classification,
    chrome: chromeCell,
    webkit: webkitCell,
    ratio: classification.check === "absolute" ? null : ratioOf(chromeCell, webkitCell),
  };

  return { ...base, ...judge(base, ran) };
}

function ownRow(gate: Gate): Row {
  const webkit: Cell = { kind: "measured", measured: gate.measured, pass: gate.pass };

  return {
    scenario: gate.scenario,
    name: gate.name,
    target: gate.target,
    classification: classifyOwn(gate),
    chrome: { kind: "n/a", why: "WebKit only" },
    webkit,
    ratio: null,
    verdict: gate.pass ? "pass" : "fail",
    why: gate.pass ? "" : "WebKit misses the absolute target",
  };
}

function listOf(side: EngineGates): Gate[] {
  return side === null || "error" in side ? [] : side.gates;
}

function whyMissing(side: EngineGates, label: string): string {
  if (side === null) {
    return `${label} not run`;
  }

  return "error" in side ? side.error : `no ${label} gate`;
}

/* gates come from the same functions, so they pair by position */
export function compareEngines(chrome: EngineGates, webkit: EngineGates): Row[] {
  const left = listOf(chrome);
  const right = listOf(webkit);
  const missing: [string, string] = [whyMissing(chrome, "Chrome"), whyMissing(webkit, "WebKit")];
  const ran: Ran = { chrome: chrome !== null, webkit: webkit !== null };
  const length = Math.max(left.length, right.length);
  const rows: Row[] = [];

  for (let index = 0; index < length; index += 1) {
    const [one, two] = [left[index], right[index]];

    if (one !== undefined && two !== undefined && one.scenario !== two.scenario) {
      throw new Error(`gate ${index} is ${one.scenario} on Chrome but ${two.scenario} on WebKit`);
    }

    rows.push(rowOf(one, two, missing, ran));
  }

  const own = webkit === null || "error" in webkit ? [] : webkit.own;

  return [...rows, ...own.map(ownRow)];
}
