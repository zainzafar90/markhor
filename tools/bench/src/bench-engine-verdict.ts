import type { Classification } from "./bench-engine-classes.ts";

const RATIO_WARN = 1.5;
const RATIO_FAIL = 2.5;

/* over the limit by this much warns */
const GRACE = 1.05;

export type Verdict = "pass" | "warn" | "fail";

export type Cell =
  | { kind: "measured"; measured: string; value: number; pass: boolean; limit?: number }
  | { kind: "n/a"; why: string }
  | { kind: "not measured"; why: string };

export type RowBase = {
  scenario: string;
  name: string;
  target: string;
  classification: Classification;
  chrome: Cell;
  webkit: Cell;
  ratio: number | null;
};

export type Judged = { verdict: Verdict; why: string };

export function ratioOf(chrome: Cell, webkit: Cell): number | null {
  if (chrome.kind !== "measured" || webkit.kind !== "measured") {
    return null;
  }

  const base = chrome.value;
  const value = webkit.value;

  if (base === 0 && value === 0) {
    return 1;
  }

  return Number.isFinite(base) && Number.isFinite(value) && base > 0 ? value / base : null;
}

export type Ran = { chrome: boolean; webkit: boolean };

type Measured = Extract<Cell, { kind: "measured" }>;

function missed(cell: Measured, label: string, why: string): Judged {
  const near = cell.limit !== undefined && cell.value <= cell.limit * GRACE;

  return near
    ? { verdict: "warn", why: `${label} within 5% of the target` }
    : { verdict: "fail", why: `${label} ${why}` };
}

function passOf(cell: Cell, label: string): Judged {
  if (cell.kind !== "measured") {
    return { verdict: "fail", why: `${label} not measured: ${cell.why}` };
  }

  return cell.pass ? { verdict: "pass", why: "" } : missed(cell, label, "misses the target");
}

/* no Chrome, so no ratio can pass */
function webkitAlone(row: RowBase): Judged {
  const judged = passOf(row.webkit, "WebKit");

  if (judged.verdict === "fail" || row.classification.check === "absolute") {
    return judged;
  }

  return { verdict: "warn", why: "ratio not checked: Chrome not run" };
}

function judgeWebkit(row: RowBase): Judged {
  const { webkit, classification, ratio } = row;

  if (classification.class === "chrome-only") {
    return classification.allowlisted === null
      ? { verdict: "fail", why: "n/a on WebKit and not allowlisted" }
      : { verdict: "pass", why: `n/a on WebKit (allowlisted: ${classification.allowlisted})` };
  }

  if (webkit.kind !== "measured") {
    return { verdict: "fail", why: `WebKit not measured: ${webkit.why}` };
  }

  if (!webkit.pass) {
    return missed(webkit, "WebKit", "misses the absolute target");
  }

  if (classification.check === "equal") {
    return ratio === 1
      ? { verdict: "pass", why: "" }
      : { verdict: "fail", why: "WebKit differs from Chrome" };
  }

  if (classification.check !== "ratio") {
    return { verdict: "pass", why: "" };
  }

  if (ratio === null) {
    return { verdict: "fail", why: "ratio not measured" };
  }

  if (ratio > RATIO_FAIL) {
    return { verdict: "fail", why: `ratio above ${RATIO_FAIL}×` };
  }

  return ratio > RATIO_WARN
    ? { verdict: "warn", why: `ratio above ${RATIO_WARN}×` }
    : { verdict: "pass", why: "" };
}

export function judge(row: RowBase, ran: Ran): Judged {
  if (!ran.webkit) {
    return passOf(row.chrome, "Chrome");
  }

  if (!ran.chrome) {
    return webkitAlone(row);
  }

  const chrome = passOf(row.chrome, "Chrome");

  if (chrome.verdict === "fail") {
    return chrome;
  }

  const webkit = judgeWebkit(row);

  return webkit.verdict === "pass" ? chrome : webkit;
}
