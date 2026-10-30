/* Same-server web numbers for the GPUI spike. Reuses tools/bench. */
import { execFileSync } from "node:child_process";
import { createRequire } from "node:module";

import type { Browser } from "playwright";

import { openClient } from "../../../tools/bench/src/bench-browser.ts";
import type { MarkhorServer } from "../../../tools/bench/src/bench-server.ts";
import { loadOlderInPage, openChatInPage } from "../../../tools/bench/src/page-actions.ts";

const benchRequire = createRequire(new URL("../../../tools/bench/package.json", import.meta.url));
const { chromium } = benchRequire("playwright") as typeof import("playwright");

const TITLE = "Seed chat 1";
const PRELOAD_BLOCKS = 2_100;
const PAGE_TIMEOUT_MS = 15_000;

function env(name: string): string {
  const value = process.env[name];

  if (!value) {
    throw new Error(`${name} is not set`);
  }

  return value;
}

/* resident KiB of a process's descendants */
function treeRssKib(root: number): number {
  const table = execFileSync("ps", ["-Ao", "pid=,ppid=,rss="], { encoding: "utf8" });
  const rows = table
    .trim()
    .split("\n")
    .map((line) => line.trim().split(/\s+/).map(Number));
  const inTree = new Set([root]);
  let grew = true;

  while (grew) {
    grew = false;
    for (const [pid, ppid] of rows) {
      if (pid !== undefined && ppid !== undefined && inTree.has(ppid) && !inTree.has(pid)) {
        inTree.add(pid);
        grew = true;
      }
    }
  }

  inTree.delete(root);

  return rows.reduce((sum, [pid, , rss]) => (inTree.has(pid ?? -1) ? sum + (rss ?? 0) : sum), 0);
}

function newestPageFetchMs(): number {
  const entry = performance
    .getEntriesByType("resource")
    .find((item) => item.name.includes("/blocks") && !item.name.includes("before="));

  return entry ? entry.duration : Number.NaN;
}

async function scrollFrames(seconds: number): Promise<{ frameMs: number[]; px: number }> {
  const transcript = document.querySelector<HTMLElement>(".transcript");

  if (!transcript) {
    throw new Error("no .transcript element");
  }

  transcript.scrollTop = transcript.scrollHeight;
  await new Promise((resolve) => setTimeout(resolve, 500));

  const startTop = transcript.scrollTop;
  const frameMs: number[] = [];
  const startedAt = performance.now();
  let last = startedAt;

  await new Promise<void>((resolve) => {
    const step = (now: number): void => {
      const timeLeft = seconds * 1000 - (now - startedAt);
      const remaining = transcript.scrollTop - 1_000;

      frameMs.push(now - last);

      if (timeLeft <= 0 || remaining <= 0) {
        resolve();
        return;
      }

      transcript.scrollTop -= remaining * Math.min(1, (now - last) / timeLeft);
      last = now;
      requestAnimationFrame(step);
    };

    requestAnimationFrame(step);
  });

  return { frameMs: frameMs.slice(1), px: startTop - transcript.scrollTop };
}

async function coldOpen(browser: Browser, server: MarkhorServer, chat: string) {
  const client = await openClient(browser, server, chat);

  try {
    const coldOpenMs = await client.page.evaluate(openChatInPage, { title: TITLE, click: false });
    const fetchMs = await client.page.evaluate(newestPageFetchMs);
    const heap = await client.heapUsedBytes();

    return { coldOpenMs, fetchMs, heapMib: heap / 1048576, treeRssMib: treeRssKib(process.pid) / 1024 };
  } finally {
    await client.close();
  }
}

async function scroll(browser: Browser, server: MarkhorServer, chat: string, seconds: number) {
  const client = await openClient(browser, server, chat);

  try {
    await client.page.evaluate(openChatInPage, { title: TITLE, click: false });

    let loaded = 0;

    while (loaded < PRELOAD_BLOCKS) {
      const next = await client.page.evaluate(loadOlderInPage, PAGE_TIMEOUT_MS);

      if (next <= loaded) {
        throw new Error(`history stopped loading at ${next}`);
      }

      loaded = next;
    }

    return { loaded, ...(await client.page.evaluate(scrollFrames, seconds)) };
  } finally {
    await client.close();
  }
}

async function main(): Promise<void> {
  const server: MarkhorServer = {
    origin: env("MARKHOR_URL"),
    token: env("MARKHOR_TOKEN"),
    pid: -1,
    stop: async () => {},
  };
  const chat = env("MARKHOR_CHATS").split(",")[0] ?? "";
  const runs = Number(process.env["RUNS"] ?? "5");
  const headless = process.env["HEADED"] !== "1";
  const browser = await chromium.launch({ headless });

  try {
    for (let index = 0; index < runs; index += 1) {
      const result =
        env("MODE") === "scroll"
          ? await scroll(browser, server, chat, Number(process.env["SCROLL_SECONDS"] ?? "30"))
          : await coldOpen(browser, server, chat);

      console.log(`WEB_RESULT ${JSON.stringify({ mode: env("MODE"), headless, ...result })}`);
    }
  } finally {
    await browser.close();
  }
}

await main();
