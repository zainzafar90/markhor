import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";

import type { Row } from "./bench-engine-compare.ts";
import type { NoteRow } from "./bench-engine-runs.ts";
import type { Engine } from "./bench-engine.ts";
import type { MachineInfo } from "./bench-machine.ts";
import type { BenchOptions } from "./bench-options.ts";
import {
  cellText,
  engineLines,
  gateTable,
  noteTable,
  verdictCounts,
} from "./bench-report-engines.ts";
import { ENGINE_METHOD, METHOD } from "./bench-report-method.ts";

export type Report = {
  startedAt: Date;
  options: BenchOptions;
  machine: MachineInfo;
  rows: Row[];
  notes: NoteRow[];
  /* why an engine's group produced no gates */
  failures: string[];
  results: Record<Engine, object[]>;
};

function sizesLine(options: BenchOptions): string {
  const s = options.sizes;

  return (
    `${options.quick ? "Quick" : "Full"} run: ${s.messages.toLocaleString("en")} messages per seeded chat, ` +
    `${s.switches} warm switches, ${s.scrollBlocks} blocks scrolled in ${s.scrollSeconds} s, ` +
    `${s.sessions} chats streaming at ${s.tokensPerSecond} tokens/s for ${s.streamSeconds} s, ` +
    `${s.cycles} switch and reconnect cycles, ${s.offlineSeconds} s offline at ${s.offlineAtSeconds} s, ` +
    `${s.coldOpens} cold opens, ${s.preloadSwitches} preloaded switches across ${s.preloadChats} chats of ` +
    `${s.preloadMessages.toLocaleString("en")} messages (${s.hoverDwellMs} ms hover).`
  );
}

export function renderMarkdown(report: Report): string {
  const { machine } = report;
  const failures = report.failures.map((why) => `- Not measured, a run group failed: ${why}`);

  return [
    `# Zenro benchmark: ${report.options.label}`,
    "",
    `Run ${report.startedAt.toISOString()} on commit \`${machine.commit}\` with \`pnpm bench\`` +
      `${report.options.quick ? " --quick" : ""}. ${verdictCounts(report.rows)}.`,
    "",
    ...engineLines(machine),
    ...failures,
    "",
    sizesLine(report.options),
    "",
    "## Gates",
    "",
    gateTable(report.rows),
    "",
    "## Other numbers",
    "",
    noteTable(report.notes),
    "",
    "## Machine",
    "",
    `- Chip: ${machine.chip}`,
    `- RAM: ${machine.ramGiB} GiB`,
    `- OS: ${machine.os}`,
    ...engineLines(machine),
    `- Node: ${machine.node}`,
    "",
    "## Method",
    "",
    ...METHOD,
    ...ENGINE_METHOD,
    "",
  ].join("\n");
}

function stamp(date: Date): string {
  return date
    .toISOString()
    .replaceAll(":", "-")
    .replace(/\.\d+Z$/, "Z");
}

function pad(value: number): string {
  return String(value).padStart(2, "0");
}

function localDate(date: Date): string {
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
}

/* returns [json path, markdown path] */
export async function writeReport(root: string, report: Report): Promise<[string, string]> {
  const resultsDir = join(root, "tools/bench/results");
  const perfDir = join(root, "docs/perf");
  const jsonPath = join(resultsDir, `${stamp(report.startedAt)}.json`);
  const markdownPath = join(perfDir, `${localDate(report.startedAt)}-${report.options.label}.md`);

  await mkdir(resultsDir, { recursive: true });
  await mkdir(perfDir, { recursive: true });
  await writeFile(jsonPath, `${JSON.stringify(report, null, 2)}\n`);
  await writeFile(markdownPath, renderMarkdown(report));

  return [jsonPath, markdownPath];
}

/* one console line per row */
export function logRows(rows: readonly Row[]): void {
  for (const row of rows) {
    console.log(
      `${row.verdict} ${row.scenario} ${row.name}: ${cellText(row.chrome)} | ${cellText(row.webkit)} ` +
        `(${row.why || row.target})`,
    );
  }
}
