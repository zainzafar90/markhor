import { resolve } from "node:path";
import { chromium } from "playwright";

import { withDataDir } from "./bench-data-dir.ts";
import { inputGates, inputNotes, type InputResults } from "./bench-gates-input.ts";
import { machineInfo } from "./bench-machine.ts";
import { parseOptions } from "./bench-options.ts";
import { writeReport, type ReportPage } from "./bench-report.ts";
import { findArtifacts, startZenro, type Artifacts, type ZenroServer } from "./bench-server.ts";
import { runAttachments } from "./scenario-attachments.ts";
import { runSteer } from "./scenario-steer.ts";
import { runUploadApi } from "./scenario-upload-api.ts";

const ROOT = resolve(import.meta.dirname, "../../..");

const PAGE: ReportPage = {
  command: "pnpm bench:input",
  summary:
    "S9 and S10 on `zenro serve --harness fake`, a fresh server per group (the server allows 120 " +
    "POSTs a minute). Live turns are fake turns sent with `[fake:hang]`; the fake agent takes steers at once.",
  method: [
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
  ],
};

/* a fresh rate-limit bucket per group */
function onServer<T>(artifacts: Artifacts, use: (server: ZenroServer) => Promise<T>): Promise<T> {
  return withDataDir(async (dir) => {
    const server = await startZenro(artifacts, dir);

    try {
      return await use(server);
    } finally {
      await server.stop();
    }
  });
}

/* S9 steer and S10a–d attachments */
async function main(): Promise<number> {
  const options = parseOptions(["--label", "input", ...process.argv.slice(2)]);
  const artifacts = findArtifacts(ROOT);
  const startedAt = new Date();
  const browser = await chromium.launch({ headless: true });

  try {
    const machine = await machineInfo(browser.version(), ROOT);

    console.log("bench: S9 steer");
    const steer = await onServer(artifacts, (server) => runSteer(browser, server));

    console.log("bench: S10a-c attachments in the web app");
    const attachments = await onServer(artifacts, (server) => runAttachments(browser, server));

    console.log("bench: S10c-d uploads and sends from node");
    const uploads = await onServer(artifacts, runUploadApi);

    const results: InputResults = { steer, attachments, uploads };
    const gates = inputGates(results);
    const report = { startedAt, options, machine, gates, notes: inputNotes(results), results };
    const [jsonPath, markdownPath] = await writeReport(ROOT, report, PAGE);

    for (const gate of gates) {
      console.log(
        `${gate.pass ? "pass" : "FAIL"} ${gate.scenario} ${gate.name}: ${gate.measured} (${gate.target})`,
      );
    }

    console.log(`bench: wrote ${jsonPath} and ${markdownPath}`);

    return gates.every((gate) => gate.pass) ? 0 : 1;
  } finally {
    await browser.close();
  }
}

main().then(
  (code) => {
    process.exitCode = code;
  },
  (error: unknown) => {
    console.error("bench-input failed:", error);
    process.exitCode = 2;
  },
);
