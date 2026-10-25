import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";

import type { Gate } from "./bench-gates.ts";
import type { MachineInfo } from "./bench-machine.ts";
import type { Note } from "./bench-notes.ts";
import type { BenchOptions } from "./bench-options.ts";

export type Report = {
  startedAt: Date;
  options: BenchOptions;
  machine: MachineInfo;
  gates: Gate[];
  notes: Note[];
  results: object;
};

/* what the markdown says about the run */
export type ReportPage = { command: string; summary: string; method: readonly string[] };

const METHOD = [
  "- **Long tasks:** `PerformanceObserver('longtask')` in the page, counted inside the S2 scroll window.",
  "- **FPS:** `requestAnimationFrame` frames during a scripted upward scroll (`scrollTop` per frame) that " +
    "crosses every preloaded block in a fixed time.",
  "- **Event → paint:** the app exposes no SSE hook outside mock mode, so the bench wraps `fetch` for " +
    "`/v1/events`, tees the body and timestamps each `run.text` chunk for the viewed chat on receipt; a " +
    "`MutationObserver` on `.assistant-text` then waits one `requestAnimationFrame` plus a `MessageChannel` " +
    "turn for the paint. Clients reach the server through a loopback TCP proxy.",
  "- **Client memory:** CDP `HeapProfiler.collectGarbage`, then `Performance.getMetrics` `JSHeapUsedSize`.",
  "- **Server RSS:** `ps -o rss=` on the `zenro` process every second.",
  "- **Reconnect bytes:** CDP `Network.dataReceived` body bytes from going online until the client has seen the " +
    "journal head; missed bytes come from an always-online reference SSE reader over the offline window. " +
    "Offline = Chromium offline mode plus the proxy cutting open sockets (offline mode alone keeps streams open).",
  "- **Cold open (S6):** a fresh browser context opens `/?c=<chat>` straight from the server (no proxy); an init " +
    "script's `MutationObserver` waits for the first `.transcript-row`, then one `requestAnimationFrame` plus a " +
    "`MessageChannel` turn; the time is `performance.now()` from navigation start. The same context then waits for " +
    '`data-phase="ready"`, 500 ms for the IndexedDB snapshot write, and reloads: that reload is the run with a ' +
    "snapshot. The gate takes the median run.",
  "- **Frame-aligned switch (S7):** the click runs inside a `requestAnimationFrame` callback (Chrome delivers input " +
    "at a frame's start), then a `MessageChannel` turn waits for that frame's paint; if the chat is not painted yet " +
    '(`data-phase="ready"` with rows), it waits for the next frames. This leaves out the 0–16.7 ms wait for the ' +
    "next vsync that the S1 click-anytime switch includes.",
  "- **Preloaded switch (S7):** a separate server with 7 chats (more than the 5 the client keeps warm) and full " +
    "100-block newest pages. Each switch targets the least recently used chat, so it is cold: the pointer hovers its " +
    "sidebar row (Playwright mouse), rests for the dwell time, then the frame-aligned click above. The same number of " +
    "switches without a hover gives the cold comparison.",
  "- **Composer keys (S11):** a capture `keydown` listener notes the dispatch time, a `MessageChannel` turn " +
    "posted there marks the end of the key's handlers and render, then `requestAnimationFrame` plus a " +
    "`MessageChannel` turn marks the paint. Frame-aligned = (render done − dispatch) + (paint − that frame's " +
    "start), the S3 start (when JS receives the input) without the vsync wait, as S7 does. Raw runs from " +
    "`event.timeStamp`: headless Chromium dispatches keys about one frame after it, on `main` too. The chat has " +
    "every seeded page loaded first.",
  "- **`@` files (S12):** a git repo of 100k tracked files; cold = a fresh server and browser, `@` to the first " +
    "painted rows; warm = 50 queries, last key to rows whose listbox `data-query` matches.",
];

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

function mainPage(options: BenchOptions): ReportPage {
  return {
    command: `pnpm bench${options.quick ? " --quick" : ""}`,
    summary: sizesLine(options),
    method: METHOD,
  };
}

export function renderMarkdown(
  report: Report,
  page: ReportPage = mainPage(report.options),
): string {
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
    `Run ${report.startedAt.toISOString()} on commit \`${machine.commit}\` with \`${page.command}\`. ` +
      `${failed} of ${gates.length} gates failed.`,
    "",
    page.summary,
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
    ...page.method,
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
export async function writeReport(
  root: string,
  report: Report,
  page: ReportPage = mainPage(report.options),
): Promise<[string, string]> {
  const resultsDir = join(root, "tools/bench/results");
  const perfDir = join(root, "docs/perf");
  const jsonPath = join(resultsDir, `${stamp(report.startedAt)}.json`);
  const markdownPath = join(perfDir, `${localDate(report.startedAt)}-${report.options.label}.md`);

  await mkdir(resultsDir, { recursive: true });
  await mkdir(perfDir, { recursive: true });
  await writeFile(jsonPath, `${JSON.stringify(report, null, 2)}\n`);
  await writeFile(markdownPath, renderMarkdown(report, page));

  return [jsonPath, markdownPath];
}
