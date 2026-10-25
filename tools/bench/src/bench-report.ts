import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";

import type { Gate } from "./bench-gates.ts";
import type { MachineInfo } from "./bench-machine.ts";
import type { Note } from "./bench-notes.ts";
import type { BenchOptions } from "./bench-options.ts";
import { METHOD } from "./bench-report-method.ts";

export type Report = {
  startedAt: Date;
  options: BenchOptions;
  machine: MachineInfo;
  gates: Gate[];
  notes: Note[];
  results: object;
};

function line(cells: string[]): string {
  return `| ${cells.join(" | ")} |`;
}

function table(header: string[], rows: string[][]): string {
  return [line(header), line(header.map(() => "---")), ...rows.map(line)].join("\n");
}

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
  const { machine, gates } = report;
  const failed = gates.filter((gate) => !gate.pass).length;
  const gateRows = gates.map((gate) => [
    gate.scenario,
    gate.name,
    gate.target,
    gate.measured,
    gate.pass ? "pass" : "**FAIL**",
  ]);
  const noteRows = report.notes.map((note) => [note.scenario, note.name, note.value]);

  return [
    `# Zenro benchmark: ${report.options.label}`,
    "",
    `Run ${report.startedAt.toISOString()} on commit \`${machine.commit}\` with \`pnpm bench\`` +
      `${report.options.quick ? " --quick" : ""}. ${failed} of ${gates.length} gates failed.`,
    "",
    sizesLine(report.options),
    "",
    "## Gates",
    "",
    table(["Scenario", "Gate", "Target", "Measured", "Result"], gateRows),
    "",
    "## Other numbers",
    "",
    table(["Scenario", "What", "Value"], noteRows),
    "",
    "## Machine",
    "",
    `- Chip: ${machine.chip}`,
    `- RAM: ${machine.ramGiB} GiB`,
    `- OS: ${machine.os}`,
    `- Chromium: ${machine.chromium} (Playwright, headless)`,
    `- Node: ${machine.node}`,
    "",
    "## Method",
    "",
    ...METHOD,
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
