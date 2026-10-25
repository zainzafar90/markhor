import type { Browser, BrowserContext, CDPSession, Page } from "playwright";

import { startCutProxy } from "./bench-proxy.ts";
import { installProbe } from "./page-probe.ts";
import type { ZenroServer } from "./bench-server.ts";

const CONNECT_TIMEOUT_MS = 30_000;

const DEFAULT_VIEWPORT = { width: 1280, height: 800 };

/* S14: room for the timeline strip beside the text */
export type WideLayout = { viewport: { width: number; height: number } };

/* init script; the panel would narrow the chat */
function closeSessionPanel(): void {
  window.localStorage.setItem("zenro.session-panel", "closed");
}

type Received = { at: number; bytes: number; url: string };

export type ByteMeter = {
  /* response body bytes received in [from, to] */
  bytesBetween(from: number, to: number): number;
  urlsBetween(from: number, to: number): string[];
  /* body bytes of responses whose URL has part */
  bytesFor(part: string, from: number, to: number): number;
};

export type BenchClient = {
  context: BrowserContext;
  page: Page;
  cdp: CDPSession;
  meter: ByteMeter;
  heapUsedBytes(): Promise<number>;
  goOffline(): Promise<void>;
  goOnline(): Promise<void>;
  waitConnected(): Promise<void>;
  close(): Promise<void>;
};

function metric(metrics: { name: string; value: number }[], name: string): number {
  const found = metrics.find((entry) => entry.name === name);

  if (!found) {
    throw new Error(`CDP Performance.getMetrics has no ${name}`);
  }

  return found.value;
}

async function watchBytes(cdp: CDPSession): Promise<ByteMeter> {
  const urls = new Map<string, string>();
  const received: Received[] = [];

  cdp.on("Network.requestWillBeSent", (event) => urls.set(event.requestId, event.request.url));
  cdp.on("Network.dataReceived", (event) => {
    received.push({
      at: Date.now(),
      bytes: event.dataLength,
      url: urls.get(event.requestId) ?? "",
    });
  });
  await cdp.send("Network.enable");

  const within = (from: number, to: number): Received[] =>
    received.filter((entry) => entry.at >= from && entry.at <= to);

  return {
    bytesBetween: (from, to) => within(from, to).reduce((sum, entry) => sum + entry.bytes, 0),
    urlsBetween: (from, to) => [...new Set(within(from, to).map((entry) => entry.url))],
    bytesFor: (part, from, to) =>
      within(from, to)
        .filter((entry) => entry.url.includes(part))
        .reduce((sum, entry) => sum + entry.bytes, 0),
  };
}

export async function openClient(
  browser: Browser,
  server: ZenroServer,
  conversation: string | null,
  beforeGoto: (page: Page) => void = () => {},
  wide: WideLayout | null = null,
): Promise<BenchClient> {
  const proxy = await startCutProxy(server);
  const context = await browser.newContext({ viewport: wide?.viewport ?? DEFAULT_VIEWPORT });

  await context.addInitScript(installProbe);

  if (wide !== null) {
    await context.addInitScript(closeSessionPanel);
  }

  const page = await context.newPage();
  const cdp = await context.newCDPSession(page);
  const meter = await watchBytes(cdp);
  const search = conversation === null ? "" : `?c=${conversation}`;

  page.on("console", (message) => {
    /* the bench cuts streams on purpose */
    if (message.type() === "error" && !message.text().startsWith("Failed to load resource")) {
      console.error(`bench page error: ${message.text().slice(0, 300)}`);
    }
  });
  await cdp.send("Performance.enable");
  beforeGoto(page);
  await page.goto(`${proxy.server.origin}/${search}#token=${server.token}`);

  const client: BenchClient = {
    context,
    page,
    cdp,
    meter,
    async heapUsedBytes() {
      await cdp.send("HeapProfiler.collectGarbage");

      const { metrics } = await cdp.send("Performance.getMetrics");

      return metric(metrics, "JSHeapUsedSize");
    },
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
