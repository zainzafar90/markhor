import type { Classification } from "./bench-engine-classes.ts";
import type { Row } from "./bench-engine-compare.ts";
import type { NoteRow } from "./bench-engine-runs.ts";
import type { Cell } from "./bench-engine-verdict.ts";
import type { MachineInfo } from "./bench-machine.ts";

export const NOT_SAFARI = "not Safari, not WKWebView";

function line(cells: readonly string[]): string {
  return `| ${cells.map((cell) => cell.replaceAll("|", "\\|")).join(" | ")} |`;
}

export function table(header: readonly string[], rows: readonly string[][]): string {
  return [line(header), line(header.map(() => "---")), ...rows.map(line)].join("\n");
}

function classLabel(classification: Classification): string {
  if (classification.class === "shared") {
    return "Shared";
  }

  if (classification.class === "chrome-only") {
    return `Chrome-only, n/a on WebKit (${classification.method})`;
  }

  return `Engine-specific (${classification.method})`;
}

export function cellText(cell: Cell): string {
  if (cell.kind === "measured") {
    return cell.pass ? cell.measured : `${cell.measured} ✗`;
  }

  return cell.kind === "n/a" ? cell.why : `not measured (${cell.why})`;
}

function resultText(row: Row): string {
  const why = row.why === "" ? "" : `: ${row.why}`;

  if (row.verdict === "pass") {
    return `pass${why}`;
  }

  return `**${row.verdict.toUpperCase()}**${why}`;
}

export function gateTable(rows: readonly Row[]): string {
  return table(
    ["Scenario", "Gate", "Class", "Target", "Chrome", "WebKit", "Ratio", "Result"],
    rows.map((row) => [
      row.scenario,
      row.name,
      classLabel(row.classification),
      row.target,
      cellText(row.chrome),
      cellText(row.webkit),
      row.ratio === null ? "—" : `${row.ratio.toFixed(2)}×`,
      resultText(row),
    ]),
  );
}

export function noteTable(notes: readonly NoteRow[]): string {
  return table(
    ["Scenario", "What", "Chrome", "WebKit"],
    notes.map((note) => [note.scenario, note.name, note.chrome, note.webkit]),
  );
}

export function engineLines(machine: MachineInfo): string[] {
  const chromium =
    machine.chromium === null ? "not run" : `${machine.chromium} (Playwright, headless)`;
  const webkit =
    machine.webkit === null
      ? "not run"
      : `Playwright WebKit ${machine.webkit}, headless, on ${machine.os}; ${NOT_SAFARI}`;

  return [`- Chromium: ${chromium}`, `- WebKit: ${webkit}`];
}

export function verdictCounts(rows: readonly Row[]): string {
  const count = (verdict: Row["verdict"]): number =>
    rows.filter((row) => row.verdict === verdict).length;

  return `${count("fail")} of ${rows.length} gates failed, ${count("warn")} warned`;
}
