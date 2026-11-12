import type { Browser, CDPSession, Page } from "playwright";

import { conversationStatuses, createConversation, waitIdle } from "./bench-api.ts";
import { openClient, type BenchClient } from "./bench-browser.ts";
import { engineOf } from "./bench-engine.ts";
import { footprintBytes, webContentPids } from "./bench-engine-memory.ts";
import { sampleRssKib } from "./bench-server-rss.ts";
import type { MarkhorServer } from "./bench-server.ts";
import { cpuMs } from "./bench-search-calls.ts";
import { sleep, waitUntil } from "./bench-stats.ts";
import { chromiumProcs, webkitProcs, type ClientProcs } from "./bench-turns-process.ts";
import { sampleEvery, type Sampler, type Series } from "./bench-turns-sample.ts";

/* one reply: ~1,500 words of markdown at 100 words/s, plus two tools */
export const TURN_SECONDS = 15;
export const TURN_RATE = 100;
const SAMPLE_MS = 1_000;
const SETTLE_MS = 2_000;
const TURN_TIMEOUT_MS = 90_000;

export type TurnsResult = {
  turns: number;
  wallSeconds: number;
  clientCpuSeconds: number;
  gpuCpuSeconds: number;
  /* Chromium only: summed Performance.getMetrics deltas */
  mainThreadSeconds: number | null;
  scriptSeconds: number | null;
  footprint: Series | null;
  rss: Series | null;
  jsHeap: Series | null;
  serverCpuSeconds: number;
  serverRss: Series | null;
};

async function cpuSeconds(pids: readonly number[]): Promise<number> {
  const each = await Promise.all(pids.map((pid) => cpuMs(pid)));

  return each.reduce((sum, value) => sum + value, 0) / 1000;
}

async function metrics(cdp: CDPSession): Promise<Map<string, number>> {
  const { metrics: list } = await cdp.send("Performance.getMetrics");

  return new Map(list.map((entry) => [entry.name, entry.value]));
}

function need(values: Map<string, number>, name: string): number {
  const value = values.get(name);

  if (value === undefined) {
    throw new Error(`CDP Performance.getMetrics has no ${name}`);
  }

  return value;
}

async function paintedTwice(page: Page): Promise<void> {
  await page.evaluate(
    () =>
      new Promise<void>((resolve) => {
        requestAnimationFrame(() => requestAnimationFrame(() => resolve()));
      }),
  );
}

async function runTurn(page: Page, server: MarkhorServer, id: string, turn: number): Promise<void> {
  const box = page.locator(".composer-input");
  const prompt = `Tighten the retry queue, step ${turn} [fake:mixed=${TURN_SECONDS}@${TURN_RATE}]`;

  await box.click();
  await box.pressSequentially(prompt);
  await box.press("Enter");
  await waitUntil(
    async () => (await conversationStatuses(server)).get(id) !== "idle",
    TURN_TIMEOUT_MS,
    `turn ${turn} to start`,
    50,
  );
  await waitIdle(server, [id], TURN_TIMEOUT_MS, `turn ${turn} to finish`);
  await paintedTwice(page);
}

async function procsOf(browser: Browser, client: BenchClient, before: Set<number>) {
  return client.engine === "chromium" ? chromiumProcs(browser) : webkitProcs(before);
}

function samplers(client: BenchClient, procs: ClientProcs, cdp: CDPSession | null) {
  const footprint = sampleEvery("footprint", () => footprintBytes(procs.page), SAMPLE_MS);
  const rss = sampleEvery(
    "client RSS",
    async () => (await sampleRssKib(procs.page)) * 1024,
    SAMPLE_MS,
  );
  const heap: Sampler | null =
    cdp === null
      ? null
      : sampleEvery("JS heap", async () => need(await metrics(cdp), "JSHeapUsedSize"), SAMPLE_MS);

  return { footprint, rss, heap, client };
}

export async function runTurns(
  browser: Browser,
  server: MarkhorServer,
  turns: number,
): Promise<TurnsResult> {
  const id = await createConversation(server, "Twenty turns");
  const before = engineOf(browser) === "webkit" ? await webContentPids() : new Set<number>();
  const client = await openClient(browser, server, id);

  try {
    const procs = await procsOf(browser, client, before);
    const cdp =
      client.engine === "chromium" ? await client.context.newCDPSession(client.page) : null;

    await cdp?.send("Performance.enable");
    await sleep(SETTLE_MS);

    const base = {
      cpu: await cpuSeconds([procs.page]),
      gpu: await cpuSeconds(procs.gpu),
      server: await cpuSeconds([server.pid]),
      metrics: cdp === null ? null : await metrics(cdp),
    };
    const running = samplers(client, procs, cdp);
    const serverRss = sampleEvery(
      "server RSS",
      async () => (await sampleRssKib(server.pid)) * 1024,
      SAMPLE_MS,
    );
    const startedAt = Date.now();

    for (let turn = 1; turn <= turns; turn += 1) {
      console.log(`bench: S58 turn ${turn} of ${turns}`);
      await runTurn(client.page, server, id, turn);
    }

    const wallSeconds = (Date.now() - startedAt) / 1000;
    const end = cdp === null ? null : await metrics(cdp);
    const result = {
      turns,
      wallSeconds,
      clientCpuSeconds: (await cpuSeconds([procs.page])) - base.cpu,
      gpuCpuSeconds: (await cpuSeconds(procs.gpu)) - base.gpu,
      serverCpuSeconds: (await cpuSeconds([server.pid])) - base.server,
    };
    const delta = (name: string): number | null =>
      end === null || base.metrics === null ? null : need(end, name) - need(base.metrics, name);

    return {
      ...result,
      mainThreadSeconds: delta("TaskDuration"),
      scriptSeconds: delta("ScriptDuration"),
      footprint: await running.footprint.stop(),
      rss: await running.rss.stop(),
      jsHeap: (await running.heap?.stop()) ?? null,
      serverRss: await serverRss.stop(),
    };
  } finally {
    await client.close();
  }
}
