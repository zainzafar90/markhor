import { resolve } from "node:path";

import { withDataDir } from "./bench-data-dir.ts";
import { inputGates, inputNotes, type InputResults } from "./bench-gates-input.ts";
import { machineInfo } from "./bench-machine.ts";
import { writeInputReport } from "./bench-input-report.ts";
import { launch } from "./bench-engine.ts";
import { findArtifacts, startZenro, type Artifacts, type ZenroServer } from "./bench-server.ts";
import { runAttachments } from "./scenario-attachments.ts";
import { runSteer } from "./scenario-steer.ts";
import { runUploadApi } from "./scenario-upload-api.ts";

const ROOT = resolve(import.meta.dirname, "../../..");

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

/* S9 steer and S10a–d attachments; Chromium only */
async function main(): Promise<number> {
  const artifacts = findArtifacts(ROOT);
  const startedAt = new Date();
  const browser = await launch("chromium");

  try {
    const machine = await machineInfo({ chromium: browser.version(), webkit: null }, ROOT);

    console.log("bench: S9 steer");
    const steer = await onServer(artifacts, (server) => runSteer(browser, server));

    console.log("bench: S10a-c attachments in the web app");
    const attachments = await onServer(artifacts, (server) => runAttachments(browser, server));

    console.log("bench: S10c-d uploads and sends from node");
    const uploads = await onServer(artifacts, runUploadApi);

    const results: InputResults = { steer, attachments, uploads };
    const gates = inputGates(results);
    const report = {
      startedAt,
      label: "input",
      machine,
      gates,
      notes: inputNotes(results),
      results,
    };
    const [jsonPath, markdownPath] = await writeInputReport(ROOT, report);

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
