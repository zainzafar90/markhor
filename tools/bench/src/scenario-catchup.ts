import { journalHead } from "./bench-api.ts";
import type { BenchClient } from "./bench-browser.ts";
import type { ReferenceStream } from "./bench-reference-stream.ts";
import type { MarkhorServer } from "./bench-server.ts";
import { sleep, waitUntil } from "./bench-stats.ts";

/* backoff can reach 30 s after a long outage */
const CATCH_UP_TIMEOUT_MS = 90_000;

export type CatchupResult = {
  offlineSeconds: number;
  missedEvents: number;
  missedBytes: number;
  reconnectBytes: number;
  reconnectUrls: string[];
  /* Chromium only, cross-checks the proxy count */
  cdpReconnectBytes: number | null;
  catchUpMs: number;
};

function clientSeq(client: BenchClient): Promise<number> {
  return client.page.evaluate(() => window.markhorBench?.maxSeq ?? 0);
}

/* S5: offline for a while, then size what reconnect fetched */
export async function runCatchup(
  client: BenchClient,
  reference: ReferenceStream,
  server: MarkhorServer,
  offlineSeconds: number,
): Promise<CatchupResult> {
  const seenBefore = await clientSeq(client);
  const offlineAt = Date.now();

  await client.goOffline();
  await sleep(offlineSeconds * 1000);

  const head = await journalHead(server);
  const onlineAt = Date.now();

  await client.goOnline();
  await waitUntil(
    async () => (await clientSeq(client)) >= head,
    CATCH_UP_TIMEOUT_MS,
    `client catch-up to seq ${head}`,
  );

  const caughtUpAt = Date.now();

  return {
    offlineSeconds,
    missedEvents: head - seenBefore,
    missedBytes: reference.bytesBetween(offlineAt, onlineAt),
    reconnectBytes: client.meter.bytesBetween(onlineAt, caughtUpAt),
    reconnectUrls: client.meter.urlsBetween(onlineAt, caughtUpAt),
    cdpReconnectBytes: client.cdpMeter?.bytesBetween(onlineAt, caughtUpAt) ?? null,
    catchUpMs: caughtUpAt - onlineAt,
  };
}
