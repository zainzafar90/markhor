import type { Browser } from "playwright";

import { conversationStatuses, createConversation, sendText } from "./bench-api.ts";
import { withClient, type BenchClient } from "./bench-browser.ts";
import type { ZenroServer } from "./bench-server.ts";
import { waitUntil } from "./bench-stats.ts";

const ORIGIN = "http://engine-check.test";
const STREAM_TIMEOUT_MS = 60_000;
const MIXED_STREAM = "[fake:stream=3@80]";

/* runs in the page; must stay self-contained */
async function missingFeaturesInPage(workerUrl: string): Promise<string[]> {
  const missing: string[] = [];
  const css: [string, boolean][] = [
    ["color-mix", CSS.supports("color", "color-mix(in srgb, red, blue)")],
    [":has()", CSS.supports("selector(:has(a))")],
    ["dvh", CSS.supports("height", "100dvh")],
  ];
  const worker = new Promise<boolean>((resolve) => {
    const module = new Worker(workerUrl, { type: "module" });

    module.addEventListener("message", () => resolve(true));
    module.addEventListener("error", () => resolve(false));
    setTimeout(() => resolve(false), 5_000);
  });
  const idb = new Promise<boolean>((resolve) => {
    const open = indexedDB.open("zenro-engine-check", 1);

    open.addEventListener("upgradeneeded", () => open.result.createObjectStore("values"));
    open.addEventListener("error", () => resolve(false));
    open.addEventListener("success", () => {
      const tx = open.result.transaction("values", "readwrite");

      tx.objectStore("values").put(1, "probe");
      tx.addEventListener("complete", () => resolve(true));
      tx.addEventListener("error", () => resolve(false));
    });
  });

  css.filter(([, ok]) => !ok).forEach(([name]) => missing.push(name));

  if (!(await worker)) {
    missing.push("module worker");
  }

  if (!(await idb)) {
    missing.push("IndexedDB write");
  }

  if (typeof ResizeObserver !== "function") {
    missing.push("ResizeObserver");
  }

  return missing;
}

export type FeatureCheck = { checked: number; missing: string[] };

/* B8: platform features Zenro's UI depends on */
export async function runFeatureCheck(browser: Browser): Promise<FeatureCheck> {
  const context = await browser.newContext();

  try {
    const page = await context.newPage();

    await page.route(`${ORIGIN}/**`, (route) => {
      const isWorker = route.request().url().endsWith("/worker.js");

      return route.fulfill(
        isWorker
          ? { contentType: "text/javascript", body: "self.postMessage(import.meta.url);" }
          : { contentType: "text/html", body: "<!doctype html><p>engine check</p>" },
      );
    });
    await page.goto(`${ORIGIN}/`);

    return {
      checked: 6,
      missing: await page.evaluate(missingFeaturesInPage, `${ORIGIN}/worker.js`),
    };
  } finally {
    await context.close();
  }
}

export type MixedPair = { chromePaints: number; webkitPaints: number; sameText: boolean };

function lastText(client: BenchClient): Promise<string> {
  return client.page.locator(".assistant-text").last().innerText();
}

async function paints(client: BenchClient): Promise<number> {
  return client.page.evaluate(() => window.zenroBench?.paintMs.length ?? 0);
}

/* B8: Chrome A and WebKit B on one chat */
export async function runMixedPair(
  chrome: Browser,
  webkit: Browser,
  server: ZenroServer,
): Promise<MixedPair> {
  const chat = await createConversation(server, "Mixed pair chat");

  return withClient(chrome, server, chat, (a) =>
    withClient(webkit, server, chat, (b) => mixedPair(server, chat, a, b)),
  );
}

async function mixedPair(
  server: ZenroServer,
  chat: string,
  a: BenchClient,
  b: BenchClient,
): Promise<MixedPair> {
  await sendText(server, chat, `Mixed pair ${MIXED_STREAM}`);
  await waitUntil(
    async () => (await conversationStatuses(server)).get(chat) === "idle",
    STREAM_TIMEOUT_MS,
    "the mixed pair stream to finish",
  );
  const sameText = await waitUntil(
    async () => (await lastText(a)) === (await lastText(b)),
    5_000,
    "both engines to show the same reply",
  ).then(
    () => true,
    () => false,
  );

  return { chromePaints: await paints(a), webkitPaints: await paints(b), sameText };
}
