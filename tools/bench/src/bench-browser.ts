import type { Browser, BrowserContext, Page } from "playwright";

import type { ByteMeter } from "./bench-byte-meter.ts";
import { engineOf, type Engine } from "./bench-engine.ts";
import {
  chromeProbes,
  newPid,
  webContentPids,
  webkitMemory,
  type MemoryProbe,
} from "./bench-engine-memory.ts";
import { startCutProxy } from "./bench-proxy.ts";
import { PROBE_SCRIPT, type LongTask } from "./page-probe.ts";
import type { MarkhorServer } from "./bench-server.ts";

const CONNECT_TIMEOUT_MS = 30_000;

const DEFAULT_VIEWPORT = { width: 1280, height: 800 };

/* S14 needs room for timeline strip */
export type WideLayout = { viewport: { width: number; height: number } };

type ClientOptions = { beforeGoto?: (page: Page) => void; wide?: WideLayout };

/* init script; the panel would narrow the chat */
function closeSessionPanel(): void {
  window.localStorage.setItem("markhor.session-panel", "closed");
}

export type BenchClient = {
  engine: Engine;
  context: BrowserContext;
  page: Page;
  /* proxy wire bytes, same on every engine */
  meter: ByteMeter;
  /* Chromium only: CDP body bytes, a cross-check */
  cdpMeter: ByteMeter | null;
  memoryKind: MemoryProbe["kind"];
  memoryBytes(): Promise<number>;
  goOffline(): Promise<void>;
  goOnline(): Promise<void>;
  waitConnected(): Promise<void>;
  close(): Promise<void>;
};

type Probes = { page: Page; memory: MemoryProbe; cdpMeter: ByteMeter | null };

async function openPage(context: BrowserContext, engine: Engine): Promise<Probes> {
  if (engine === "chromium") {
    const page = await context.newPage();
    const { memory, cdpMeter } = await chromeProbes(context, page);

    return { page, memory, cdpMeter };
  }

  const before = await webContentPids();
  const page = await context.newPage();

  return { page, memory: webkitMemory(newPid(before, await webContentPids())), cdpMeter: null };
}

type Proxy = Awaited<ReturnType<typeof startCutProxy>>;

export async function openClient(
  browser: Browser,
  server: MarkhorServer,
  conversation: string | null,
  options: ClientOptions = {},
): Promise<BenchClient> {
  const proxy = await startCutProxy(server);
  let context: BrowserContext | null = null;

  try {
    const viewport = options.wide?.viewport ?? DEFAULT_VIEWPORT;

    context = await browser.newContext({ viewport });

    return await openIn(context, browser, server, proxy, conversation, options);
  } catch (error) {
    try {
      await context?.close();
    } catch (closeError) {
      console.error(`bench: closing the context failed: ${String(closeError).slice(0, 300)}`);
    } finally {
      await proxy.close();
    }

    throw error;
  }
}

async function openIn(
  context: BrowserContext,
  browser: Browser,
  server: MarkhorServer,
  proxy: Proxy,
  conversation: string | null,
  { beforeGoto, wide }: ClientOptions,
): Promise<BenchClient> {
  await context.addInitScript({ content: PROBE_SCRIPT });

  if (wide !== undefined) {
    await context.addInitScript(closeSessionPanel);
  }

  const engine = engineOf(browser);
  const { page, memory, cdpMeter } = await openPage(context, engine);
  const search = conversation === null ? "" : `?c=${conversation}`;

  page.on("console", (message) => {
    /* the bench cuts streams on purpose */
    if (message.type() === "error" && !message.text().startsWith("Failed to load resource")) {
      console.error(`bench page error: ${message.text().slice(0, 300)}`);
    }
  });
  beforeGoto?.(page);
  await page.goto(`${proxy.server.origin}/${search}#token=${server.token}`);

  const client: BenchClient = {
    engine,
    context,
    page,
    meter: proxy.meter,
    cdpMeter,
    memoryKind: memory.kind,
    memoryBytes: () => memory.bytes(),
    async goOffline() {
      await context.setOffline(true);
      proxy.cut();
    },
    async goOnline() {
      await context.setOffline(false);
      proxy.restore();
    },
    async waitConnected() {
      await page.locator('[data-connection="connected"]').waitFor({ timeout: CONNECT_TIMEOUT_MS });
    },
    async close() {
      await context.close();
      await proxy.close();
    },
  };

  await client.waitConnected();

  return client;
}

/* a client for use, closed afterwards */
export async function withClient<T>(
  browser: Browser,
  server: MarkhorServer,
  conversation: string | null,
  use: (client: BenchClient) => Promise<T>,
  options: ClientOptions = {},
): Promise<T> {
  const client = await openClient(browser, server, conversation, options);

  try {
    return await use(client);
  } finally {
    await client.close();
  }
}

export function longTasksSince(page: Page, from: number): Promise<LongTask[]> {
  return page.evaluate(
    (start) => (window.markhorBench?.longTasks ?? []).filter((task) => task.start >= start),
    from,
  );
}
