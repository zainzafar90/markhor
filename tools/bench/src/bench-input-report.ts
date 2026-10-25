import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";

import type { Gate } from "./bench-gate-builders.ts";
import type { MachineInfo } from "./bench-machine.ts";
import type { Note } from "./bench-notes.ts";
import { engineLines, table } from "./bench-report-engines.ts";

export type InputReport = {
  startedAt: Date;
  label: string;
  machine: MachineInfo;
  gates: Gate[];
  notes: Note[];
  results: object;
};

const METHOD = [
  "- **Steer accept (S9):** `performance.now()` in node around one steer POST (fresh `command_id`, " +
    "`expected_run_id` from the blocks page) until its 201 body is read; 30 steers on one live turn.",
  "- **Steer click → row (S9):** a capture `click` listener on the steer button notes the dispatch time; a " +
    "`MutationObserver` waits for a `[data-testid=steer-row]` with that sample's unique text, then " +
    "`requestAnimationFrame` plus a `MessageChannel` turn marks the paint. Frame-aligned = (row in DOM − " +
    "dispatch) + (paint − that frame's start), as S11. Raw runs from `event.timeStamp`. The sender row comes " +
    "from the server's `command.accepted` event, so this includes the POST and the SSE hop.",
  "- **Second page (S9):** a second client on the same chat arms the same row watcher; node sends the steer " +
    "POST; time = row painted (`performance.timeOrigin + now()` in the page) − POST acknowledged (the same " +
    "clock in node). It includes the SSE hop, so it is stricter than the spec's “after server event”.",
  "- **Server RSS:** `ps -o rss=` on the `zenro` process: once after the 20th steer; during two 25 MiB uploads " +
    "sent at once from node, every 10 ms and after each 4 MiB chunk (the other upload is mid-chunk then).",
  "- **Tile (S10a), proxy thumbnail (S10b), web upload (S10c):** the file is built in the page (random " +
    "pixels drawn up to size, or random bytes), set on `[data-testid=attachment-input]` with a " +
    "`DataTransfer`, then a bubbling `change` event is dispatched; the time starts just before that " +
    "dispatch. A `MutationObserver` stamps the paint (`requestAnimationFrame` + `MessageChannel`) of the " +
    "first tile, of its `<img>` thumbnail and of `data-state=ready`. Long tasks come from the page's " +
    "`PerformanceObserver('longtask')`, counted from the dispatch to the thumbnail paint. The tile is " +
    "removed before the next run. The web client reaches the server through the bench's loopback proxy.",
  "- **S10b is a proxy:** Chromium cannot decode HEIC, so a 12 MP JPEG goes through the same image " +
    "worker instead. The real gate (12 MP HEIC → JPEG on iPhone Safari) is not measured.",
  "- **Send ack (S10d):** three 1 MiB PNG-signed images uploaded from node until each is `ready`, then " +
    "`performance.now()` around the `queue_next` POST with their ids until the 201 body is read.",
];

function renderInput(report: InputReport): string {
  const { machine, gates } = report;
  const failed = gates.filter((gate) => !gate.pass).length;

  return [
    `# Zenro benchmark: ${report.label}`,
    "",
    `Run ${report.startedAt.toISOString()} on commit \`${machine.commit}\` with \`pnpm bench:input\`. ` +
      `${failed} of ${gates.length} gates failed.`,
    "",
    "S9 and S10 on `zenro serve --harness fake`, Chromium only, a fresh server per group (the server " +
      "allows 120 POSTs a minute). Live turns are fake turns sent with `[fake:hang]`; the fake agent " +
      "takes steers at once.",
    "",
    "## Gates",
    "",
    table(
      ["Scenario", "Gate", "Target", "Measured", "Result"],
      gates.map((gate) => [
        gate.scenario,
        gate.name,
        gate.target,
        gate.measured,
        gate.pass ? "pass" : "**FAIL**",
      ]),
    ),
    "",
    "## Other numbers",
    "",
    table(
      ["Scenario", "What", "Value"],
      report.notes.map((note) => [note.scenario, note.name, note.value]),
    ),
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
    "",
  ].join("\n");
}

/* returns [json path, markdown path] */
export async function writeInputReport(
  root: string,
  report: InputReport,
): Promise<[string, string]> {
  const stamp = report.startedAt
    .toISOString()
    .replaceAll(":", "-")
    .replace(/\.\d+Z$/, "Z");
  const jsonPath = join(root, "tools/bench/results", `${stamp}-${report.label}.json`);
  const markdownPath = join(
    root,
    "docs/perf",
    `${report.startedAt.toISOString().slice(0, 10)}-${report.label}.md`,
  );

  await mkdir(join(root, "tools/bench/results"), { recursive: true });
  await mkdir(join(root, "docs/perf"), { recursive: true });
  await writeFile(jsonPath, `${JSON.stringify(report, null, 2)}\n`);
  await writeFile(markdownPath, renderInput(report));

  return [jsonPath, markdownPath];
}
