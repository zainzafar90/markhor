import { footprintBytes } from "./bench-engine-memory.ts";
import { atMost, MIB, timing, type Gate } from "./bench-gate-builders.ts";
import type { MarkhorServer } from "./bench-server.ts";
import { percentile, sleep, waitUntil } from "./bench-stats.ts";
import { launchHost, type WebviewHost } from "./bench-wkwebview-host.ts";
import { openChatInPage } from "./page-actions.ts";
import { installFirstRowsProbe, type FirstRows } from "./page-first-rows.ts";
import { switchInFrameInPage } from "./page-switch.ts";
import { SNAPSHOT_SETTLE_MS } from "./scenario-cold-open.ts";

const PAINT_TIMEOUT_MS = 15_000;
const FOOTPRINT_LIMIT_MIB = 700;

function finite(value: unknown, what: string): number {
  if (typeof value !== "number" || !Number.isFinite(value)) {
    throw new Error(`${what}: expected a number, got ${JSON.stringify(value)}`);
  }

  return value;
}

function isFirstRows(value: unknown): value is FirstRows {
  return (
    typeof value === "object" &&
    value !== null &&
    "ms" in value &&
    "phase" in value &&
    typeof value.phase === "string"
  );
}

async function firstRows(host: WebviewHost): Promise<FirstRows> {
  let found: FirstRows | null = null;

  await waitUntil(
    async () => {
      const rows = await host.evaluate(() => window.markhorFirstRows ?? null, null);

      found = isFirstRows(rows) ? { ms: finite(rows.ms, "first rows"), phase: rows.phase } : null;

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
  server: MarkhorServer,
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
  server: MarkhorServer,
  ids: [string, string],
  runs: number,
  switches: number,
): Promise<Gate[]> {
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
    timing("S1", "warm switch p95", percentile(warm, 0.95), 100),
    timing("S6", `cold open, without snapshot (median of ${runs})`, median(0), 800),
    timing("S6", `cold open, with snapshot (median of ${runs})`, median(1), 400),
    {
      scenario: "S6",
      name: "reopens painted from the IndexedDB snapshot",
      target: "≥ 1",
      measured: `${fromSnapshot} of ${runs}`,
      value: fromSnapshot,
      kind: "check",
      pass: fromSnapshot > 0,
    },
    timing("S7", "warm switch p95, click at frame start", percentile(frame, 0.95), 16),
    {
      scenario: "B7",
      name: "WebContent footprint, idle on the 50k chat",
      target: `≤ ${FOOTPRINT_LIMIT_MIB} MiB`,
      measured: `${footprint.toFixed(1)} MiB`,
      value: footprint,
      kind: "footprint",
      pass: atMost(footprint, FOOTPRINT_LIMIT_MIB),
    },
  ];
}
