import { resolve } from "node:path";
import { chromium } from "playwright";

import { importRun } from "./bench-import.ts";
import { findArtifacts } from "./bench-server.ts";

const ROOT = resolve(import.meta.dirname, "../../..");

/* S15 and S16 only, for quick import and to-do work */
async function main(): Promise<number> {
  const browser = await chromium.launch({ headless: true });

  try {
    const run = await importRun(browser, findArtifacts(ROOT));

    for (const gate of run.gates) {
      console.log(
        `${gate.pass ? "pass" : "FAIL"} ${gate.scenario} ${gate.name}: ${gate.measured} (${gate.target})`,
      );
    }

    for (const note of run.notes) {
      console.log(`note ${note.scenario} ${note.name}: ${note.value}`);
    }

    return run.gates.every((gate) => gate.pass) ? 0 : 1;
  } finally {
    await browser.close();
  }
}

main().then(
  (code) => {
    process.exitCode = code;
  },
  (error: unknown) => {
    console.error("bench-import failed:", error);
    process.exitCode = 2;
  },
);
