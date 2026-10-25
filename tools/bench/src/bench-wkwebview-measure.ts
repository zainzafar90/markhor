import { footprintBytes } from "./bench-engine-memory.ts";
import type { ZenroServer } from "./bench-server.ts";
import { percentile, sleep, waitUntil } from "./bench-stats.ts";
import { launchHost, type WebviewHost } from "./bench-wkwebview-host.ts";
import { openChatInPage } from "./page-actions.ts";
import { installFirstRowsProbe } from "./page-first-rows.ts";
import { switchInFrameInPage } from "./page-switch.ts";

const PAINT_TIMEOUT_MS = 15_000;
/* lets the IndexedDB snapshot write commit */
const SNAPSHOT_SETTLE_MS = 500;
const MIB = 1024 * 1024;

function row(what: string, limit: number, value: number, unit = "ms"): WebviewRow {
  return {
    what,
    target: `≤ ${limit} ${unit}`,
    value: `${value.toFixed(1)} ${unit}`,
    pass: Number.isFinite(value) && value <= limit,
  };
}

export type WebviewRow = { what: string; target: string; value: string; pass: boolean };

type FirstRows = { ms: number; phase: string };

function finite(value: unknown, what: string): number {
  if (typeof value !== "number" || !Number.isFinite(value)) {
    throw new Error(`${what}: expected a number, got ${JSON.stringify(value)}`);
  }

  return value;
}

async function firstRows(host: WebviewHost): Promise<FirstRows> {
  let found: FirstRows | null = null;

  await waitUntil(
    async () => {
      const ms = await host.evaluate(() => window.zenroFirstRows?.ms ?? null, null);
      const phase = await host.evaluate(() => window.zenroFirstRows?.phase ?? "", null);

      found = ms === null ? null : { ms: finite(ms, "first rows"), phase: String(phase) };

      return found !== null;
    },
    PAINT_TIMEOUT_MS,
    "first painted rows in WKWebView",
  );

  if (found === null) {
    throw new Error("first rows probe reported nothing");
  }

  return found;
}

async function coldOpen(
  host: WebviewHost,
  server: ZenroServer,
  chat: string,
): Promise<FirstRows[]> {
  await host.load(`${server.origin}/?c=${chat}#token=${server.token}`);

  const without = await firstRows(host);
  const ready = `.transcript[data-phase="ready"] .transcript-row`;

  await waitUntil(
    async () =>
      (await host.evaluate((selector) => document.querySelector(selector) !== null, ready)) ===
      true,
    PAINT_TIMEOUT_MS,
    "the chat to be ready",
  );
  await sleep(SNAPSHOT_SETTLE_MS);
  await host.load(`${server.origin}/?c=${chat}`);

  return [without, await firstRows(host)];
}

export async function measureWebview(
  binary: string,
  dir: string,
  server: ZenroServer,
  ids: [string, string],
  runs: number,
  switches: number,
): Promise<WebviewRow[]> {
  const probe = `(${installFirstRowsProbe.toString()})();`;
  const cold: FirstRows[][] = [];
  const warm: number[] = [];
  const frame: number[] = [];
  let footprint = Number.NaN;

  for (let run = 0; run < runs; run += 1) {
    const host = await launchHost(binary, probe, dir);

    try {
      cold.push(await coldOpen(host, server, ids[0]));

      if (run === runs - 1) {
        await host.evaluate(openChatInPage, { conversationId: ids[1], click: true });

        for (let index = 0; index < switches; index += 1) {
          const conversationId = ids[index % 2] ?? ids[0];

          warm.push(
            finite(await host.evaluate(openChatInPage, { conversationId, click: true }), "S1"),
          );
          frame.push(
            finite(await host.evaluate(switchInFrameInPage, ids[(index + 1) % 2] ?? ids[0]), "S7"),
          );
        }

        footprint = (await footprintBytes(await host.webContentPid())) / MIB;
      }
    } finally {
      await host.close();
    }
  }

  const median = (index: number): number =>
    percentile(
      cold.map((pair) => pair[index]?.ms ?? Number.NaN),
      0.5,
    );
  const fromSnapshot = cold.filter((pair) => pair[1]?.phase === "syncing").length;

  return [
    row("S1 warm switch p95", 100, percentile(warm, 0.95)),
    row(`S6 cold open, without snapshot (median of ${runs})`, 800, median(0)),
    row(`S6 cold open, with snapshot (median of ${runs})`, 400, median(1)),
    {
      what: "S6 reopens painted from the IndexedDB snapshot",
      target: "≥ 1",
      value: `${fromSnapshot} of ${runs}`,
      pass: fromSnapshot > 0,
    },
    row("S7 warm switch p95, click at frame start", 16, percentile(frame, 0.95)),
    row("WebContent footprint, idle on the 50k chat", 700, footprint, "MiB"),
  ];
}
