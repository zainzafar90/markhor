import type { Row } from "./bench-engine-compare.ts";
import type { NoteRow } from "./bench-engine-runs.ts";
import type { Engine } from "./bench-engine.ts";
import { loadLines } from "./bench-load.ts";
import type { MachineInfo } from "./bench-machine.ts";
import type { BenchOptions } from "./bench-options.ts";
import {
  cellText,
  engineLines,
  gateTable,
  noteTable,
  verdictCounts,
} from "./bench-report-engines.ts";
import { writeRunFiles } from "./bench-report-files.ts";
import {
  CHECKPOINTS_METHOD,
  ENGINE_METHOD,
  INPUT_METHOD,
  METHOD,
  PROJECT_SEARCH_METHOD,
} from "./bench-report-method.ts";
import { VERSION_LINE, VERSION_METHOD } from "./bench-report-version.ts";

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

function commandLine(options: BenchOptions): string {
  const groups = options.groups.map((group) => ` --group ${group}`).join("");

  return `pnpm bench${options.quick ? " --quick" : ""}${groups}`;
}

export function renderMarkdown(report: Report): string {
  const { machine, options } = report;
  const failures = report.failures.map((why) => `- Not measured, a run group failed: ${why}`);
  const input = options.groups.includes("input") ? INPUT_METHOD : [];
  const checkpoints = options.groups.includes("checkpoints") ? CHECKPOINTS_METHOD : [];
  const projectSearch = options.groups.includes("project-search") ? PROJECT_SEARCH_METHOD : [];

  return [
    `# Markhor benchmark: ${options.label}`,
    "",
    `Run ${report.startedAt.toISOString()} on commit \`${machine.commit}\` with ` +
      `\`${commandLine(options)}\`. ${verdictCounts(report.rows)}.`,
    "",
    VERSION_LINE,
    "",
    ...engineLines(machine),
    ...loadLines(machine.load),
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
    `- Node: ${machine.node}`,
    "",
    "## Method",
    "",
    ...METHOD,
    ...ENGINE_METHOD,
    ...VERSION_METHOD,
    ...input,
    ...checkpoints,
    ...projectSearch,
    "",
  ].join("\n");
}

/* json path first when written */
export function writeReport(root: string, report: Report): Promise<string[]> {
  return writeRunFiles(
    root,
    report.startedAt,
    report.options.label,
    renderMarkdown(report),
    report,
  );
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
