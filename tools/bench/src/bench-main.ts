import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { chromium, type Browser } from "playwright";

import { openClient } from "./bench-browser.ts";
import { evaluateGates, type Results } from "./bench-gates.ts";
import { machineInfo } from "./bench-machine.ts";
import { describeRun } from "./bench-notes.ts";
import { parseOptions, type Sizes } from "./bench-options.ts";
import { writeReport } from "./bench-report.ts";
import { findArtifacts, seedHistory, startZenro, type Artifacts } from "./bench-server.ts";
import { captureFirstPage, runOpen } from "./scenario-open.ts";
import { runScroll } from "./scenario-scroll.ts";
import { runStreaming } from "./scenario-stream.ts";

const ROOT = resolve(import.meta.dirname, "../../..");
const SEEDED_TITLES: [string, string] = ["Seed chat 1", "Seed chat 2"];

async function withDataDir<T>(use: (dir: string) => Promise<T>): Promise<T> {
  const dir = await mkdtemp(join(tmpdir(), "zenro-bench-"));

  try {
    return await use(dir);
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
}

async function seededScenarios(browser: Browser, artifacts: Artifacts, sizes: Sizes) {
  return withDataDir(async (dir) => {
    console.log(`bench: seeding 2 chats x ${sizes.messages} messages`);

    const ids = await seedHistory(artifacts, dir, sizes.messages, 2);
    const server = await startZenro(artifacts, dir);

    try {
      const armed: { firstPage?: ReturnType<typeof captureFirstPage> } = {};
      const client = await openClient(browser, server, ids[0] ?? null, (page) => {
        armed.firstPage = captureFirstPage(page, ids[0] ?? "");
      });

      try {
        const firstPage = armed.firstPage;

        if (firstPage === undefined) {
          throw new Error("first page capture was not armed");
        }

        console.log("bench: S1 open and switch");
        const open = await runOpen(client, firstPage, SEEDED_TITLES, sizes.switches);

        console.log("bench: S2 scroll");
        const scroll = await runScroll(
          client,
          SEEDED_TITLES[0],
          sizes.scrollBlocks,
          sizes.scrollSeconds,
        );

        return { open, scroll };
      } finally {
        await client.close();
      }
    } finally {
      await server.stop();
    }
  });
}

async function streamingScenarios(browser: Browser, artifacts: Artifacts, sizes: Sizes) {
  return withDataDir(async (dir) => {
    const server = await startZenro(artifacts, dir);

    try {
      console.log(`bench: S3-S5 streaming for ${sizes.streamSeconds} s`);

      return await runStreaming(browser, server, sizes);
    } finally {
      await server.stop();
    }
  });
}

async function main(): Promise<number> {
  const options = parseOptions(process.argv.slice(2));
  const artifacts = findArtifacts(ROOT);
  const startedAt = new Date();
  const browser = await chromium.launch({ headless: true });

  try {
    const machine = await machineInfo(browser.version(), ROOT);
    const seeded = await seededScenarios(browser, artifacts, options.sizes);
    const stream = await streamingScenarios(browser, artifacts, options.sizes);
    const results: Results = { ...seeded, stream };
    const gates = evaluateGates(results);
    const report = { startedAt, options, machine, gates, notes: describeRun(results), results };
    const [jsonPath, markdownPath] = await writeReport(ROOT, report);
    const failed = gates.filter((gate) => !gate.pass);

    for (const gate of gates) {
      console.log(
        `${gate.pass ? "pass" : "FAIL"} ${gate.scenario} ${gate.name}: ${gate.measured} (${gate.target})`,
      );
    }

    console.log(`bench: wrote ${jsonPath} and ${markdownPath}`);

    return failed.length === 0 ? 0 : 1;
  } finally {
    await browser.close();
  }
}

main().then(
  (code) => {
    process.exitCode = code;
  },
  (error: unknown) => {
    console.error("bench failed:", error);
    process.exitCode = 2;
  },
);
