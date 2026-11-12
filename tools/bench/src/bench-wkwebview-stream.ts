import { createConversation, sendText, waitIdle } from "./bench-api.ts";
import { footprintBytes, footprintParts } from "./bench-engine-memory.ts";
import type { Sizes } from "./bench-options.ts";
import { startCutProxy } from "./bench-proxy.ts";
import type { MarkhorServer } from "./bench-server.ts";
import { sleep } from "./bench-stats.ts";
import { launchHost, type WebviewHost } from "./bench-wkwebview-host.ts";
import { openChatInPage } from "./page-actions.ts";
import { waitConnectionInPage } from "./page-connection.ts";

const CONNECT_TIMEOUT_MS = 30_000;
const END_TIMEOUT_MS = 60_000;
/* keeps window B from hiding A, which would throttle it */
const WINDOW_OFFSET = 60;

type Reading = { warmup: number; end: number };

/* bytes of WebContent footprint, measured in the real WKWebView */
export type WebviewStream = {
  a: Reading;
  b: Reading;
  switching: Reading & {
    /* compositor buffers inside warmup and end; they swing with repaint */
    warmupGraphics: number;
    endGraphics: number;
    cyclesDone: number;
    cyclesPlanned: number;
  };
};

type Viewer = { host: WebviewHost; pid: number; proxy: Awaited<ReturnType<typeof startCutProxy>> };

async function openViewer(
  binary: string,
  dir: string,
  server: MarkhorServer,
  chat: string,
  offset: number,
): Promise<Viewer> {
  const proxy = await startCutProxy(server);
  const host = await launchHost(binary, "", dir, offset);

  await host.load(`${proxy.server.origin}/?c=${chat}#token=${server.token}`);
  await host.evaluate(waitConnectionInPage, { state: "connected", timeoutMs: CONNECT_TIMEOUT_MS });

  return { host, pid: await host.webContentPid(), proxy };
}

async function closeViewer(viewer: Viewer): Promise<void> {
  await viewer.host.close();
  await viewer.proxy.close();
}

/* a proxy cut, the app notices, the proxy returns, the app reconnects */
async function reconnect(viewer: Viewer): Promise<void> {
  const lost = viewer.host.evaluate(waitConnectionInPage, {
    state: "lost",
    timeoutMs: CONNECT_TIMEOUT_MS,
  });

  await sleep(100);
  viewer.proxy.cut();
  await lost;
  viewer.proxy.restore();
  await viewer.host.evaluate(waitConnectionInPage, {
    state: "connected",
    timeoutMs: CONNECT_TIMEOUT_MS,
  });
}

async function cycles(
  viewer: Viewer,
  ids: readonly string[],
  planned: number,
  deadline: number,
): Promise<WebviewStream["switching"]> {
  const warmupCycles = Math.max(1, Math.round(planned / 10));
  let warmup = { total: Number.NaN, graphics: Number.NaN };
  let done = 0;

  for (let cycle = 0; cycle < planned && Date.now() < deadline; cycle += 1) {
    const conversationId = ids[(cycle + 1) % ids.length] ?? "";

    await viewer.host.evaluate(openChatInPage, { conversationId, click: true });
    await reconnect(viewer);
    done += 1;

    if (done === warmupCycles) {
      warmup = await footprintParts(viewer.pid);
    }
  }

  const end = await footprintParts(viewer.pid);

  return {
    warmup: warmup.total,
    end: end.total,
    warmupGraphics: warmup.graphics,
    endGraphics: end.graphics,
    cyclesDone: done,
    cyclesPlanned: planned,
  };
}

async function offlineOnce(viewer: Viewer, seconds: number): Promise<void> {
  viewer.proxy.cut();
  await sleep(seconds * 1000);
  viewer.proxy.restore();
}

/* the S3 load and S4 cycles, in a real window rather than Playwright's */
export async function runWebviewStream(
  binary: string,
  dir: string,
  server: MarkhorServer,
  sizes: Sizes,
): Promise<WebviewStream> {
  const ids: string[] = [];

  for (let index = 1; index <= sizes.sessions; index += 1) {
    ids.push(await createConversation(server, `Webview chat ${index}`));
  }

  const a = await openViewer(binary, dir, server, ids[0] ?? "", 0);
  let b: Viewer | null = null;

  try {
    b = await openViewer(binary, dir, server, ids[1] ?? "", WINDOW_OFFSET);

    const startedAt = Date.now();
    const endsAt = startedAt + sizes.streamSeconds * 1000;
    const directive = `[fake:stream=${sizes.streamSeconds}@${sizes.tokensPerSecond}]`;

    await Promise.all(
      ids.map((id, index) => sendText(server, id, `Webview chat ${index + 1} ${directive}`)),
    );
    await sleep(sizes.warmupSeconds * 1000);

    const warm = { a: await footprintBytes(a.pid), b: await footprintBytes(b.pid) };
    const peer = b;
    const offline = sleep(startedAt + sizes.offlineAtSeconds * 1000 - Date.now()).then(() =>
      offlineOnce(peer, sizes.offlineSeconds),
    );
    const [switching] = await Promise.all([cycles(a, ids, sizes.cycles, endsAt), offline]);

    await sleep(endsAt - Date.now());
    await waitIdle(server, ids, END_TIMEOUT_MS, "every webview stream to finish");

    return {
      a: { warmup: warm.a, end: await footprintBytes(a.pid) },
      b: { warmup: warm.b, end: await footprintBytes(b.pid) },
      switching,
    };
  } finally {
    await closeViewer(a);

    if (b !== null) {
      await closeViewer(b);
    }
  }
}
