import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { chromium } from "playwright";

import { findArtifacts, startZenro } from "./bench-server.ts";
import { runFollow } from "./scenario-follow.ts";
import { runSendFollow } from "./scenario-send-follow.ts";

const ROOT = resolve(import.meta.dirname, "../../..");

/* the 10 s stream, minus the 1 s lead-in */
const SAMPLE_MS = 8_000;

function parseRuns(argv: readonly string[]): number {
  const runs = Number(argv.find((arg) => arg !== "--") ?? "5");

  if (!Number.isInteger(runs) || runs < 1 || runs > 50) {
    throw new Error("runs must be a whole number from 1 to 50");
  }

  return runs;
}

/* S8 only: painted frames where the transcript shrank */
async function main(): Promise<void> {
  const runs = parseRuns(process.argv.slice(2));
  const artifacts = findArtifacts(ROOT);
  const dir = await mkdtemp(join(tmpdir(), "zenro-shrink-"));
  const browser = await chromium.launch({ headless: true });
  const server = await startZenro(artifacts, dir);

  try {
    for (let run = 1; run <= runs; run += 1) {
      const follow = await runFollow(browser, server, SAMPLE_MS);

      console.log(
        `run ${run}: ${follow.shrinkFrames} shrink frames of ${follow.paintedFrames} ` +
          `(worst ${follow.worstShrinkPx} px), ${follow.framesOffBottom} off the bottom, ` +
          `${follow.tailOverlapFrames} covering the Working line`,
      );

      const sent = await runSendFollow(browser, server);

      console.log(
        `  after send: ${sent.framesOffBottom} of ${sent.paintedFrames} off the bottom ` +
          `(worst ${sent.worstGapPx} px)`,
      );
    }
  } finally {
    await server.stop();
    await browser.close();
    await rm(dir, { recursive: true, force: true });
  }
}

main().catch((error: unknown) => {
  console.error("bench-shrink failed:", error);
  process.exitCode = 2;
});
