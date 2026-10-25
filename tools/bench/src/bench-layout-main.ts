import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

import { layoutGates } from "./bench-gates-layout.ts";
import { engineFlag, launch } from "./bench-engine.ts";
import { findArtifacts, startZenro } from "./bench-server.ts";
import { runResizeSweep } from "./scenario-resize-sweep.ts";

const ROOT = resolve(import.meta.dirname, "../../..");

/* S17 only, for quick layout work */
async function main(): Promise<number> {
  const artifacts = findArtifacts(ROOT);
  const dir = await mkdtemp(join(tmpdir(), "zenro-layout-"));
  const browser = await launch(engineFlag(process.argv.slice(2)));
  const server = await startZenro(artifacts, dir);

  try {
    const sweep = await runResizeSweep(browser, server);
    const gates = layoutGates(sweep);

    console.log(sweep.lateMoves.join("\n"));
    console.log(`worst task: ${sweep.tasks.worstParts.join(", ")}`);
    console.log(sweep.steps.map((step) => `${step.width}:${step.pane}:${step.chatPx}`).join(" "));

    for (const gate of gates) {
      console.log(
        `${gate.pass ? "pass" : "FAIL"} ${gate.scenario} ${gate.name}: ${gate.measured} (${gate.target})`,
      );
    }

    return gates.every((gate) => gate.pass) ? 0 : 1;
  } finally {
    await server.stop();
    await browser.close();
    await rm(dir, { recursive: true, force: true });
  }
}

main().then(
  (code) => {
    process.exitCode = code;
  },
  (error: unknown) => {
    console.error("bench-layout failed:", error);
    process.exitCode = 2;
  },
);
