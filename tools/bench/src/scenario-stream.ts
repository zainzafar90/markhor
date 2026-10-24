import type { Browser } from "playwright";

import { conversationStatuses, createConversation, journalHead, sendText } from "./bench-api.ts";
import { openClient, type BenchClient } from "./bench-browser.ts";
import type { Sizes } from "./bench-options.ts";
import { openReferenceStream } from "./bench-reference-stream.ts";
import { sampleRssEvery, type ZenroServer } from "./bench-server.ts";
import { growthPercent, sleep, waitUntil } from "./bench-stats.ts";
import { runCatchup, type CatchupResult } from "./scenario-catchup.ts";
import { runSwitchCycles, type SwitchResult } from "./scenario-switch.ts";

const END_TIMEOUT_MS = 60_000;

export type ClientStream = {
  paintMs: number[];
  heapAfterWarmup: number;
  heapAtEnd: number;
  growthPercent: number;
};

export type StreamResult = {
  sessions: number;
  seconds: number;
  rssKib: number[];
  clients: { a: ClientStream; b: ClientStream };
  switching: SwitchResult;
  catchup: CatchupResult;
};

async function clientStream(client: BenchClient, heapAfterWarmup: number): Promise<ClientStream> {
  const paintMs = await client.page.evaluate(() => window.zenroBench?.paintMs.slice() ?? []);
  const heapAtEnd = await client.heapUsedBytes();

  return {
    paintMs,
    heapAfterWarmup,
    heapAtEnd,
    growthPercent: growthPercent(heapAfterWarmup, heapAtEnd),
  };
}

async function warmedUp(client: BenchClient): Promise<number> {
  const heap = await client.heapUsedBytes();

  await client.page.evaluate(() => window.zenroBench?.reset());

  return heap;
}

async function allIdle(server: ZenroServer, ids: readonly string[]): Promise<boolean> {
  const statuses = await conversationStatuses(server);

  return ids.every((id) => statuses.get(id) === "idle");
}

/* S3 with S4 on client A and S5 on client B */
export async function runStreaming(
  browser: Browser,
  server: ZenroServer,
  sizes: Sizes,
): Promise<StreamResult> {
  const ids: string[] = [];
  const titles: string[] = [];

  for (let index = 1; index <= sizes.sessions; index += 1) {
    titles.push(`Stream chat ${index}`);
    ids.push(await createConversation(server, `Stream chat ${index}`));
  }

  const reference = openReferenceStream(server, await journalHead(server));
  const a = await openClient(browser, server, ids[0] ?? null);
  const b = await openClient(browser, server, ids[1] ?? null);
  const rss = sampleRssEvery(server.pid, 1_000);

  try {
    const startedAt = Date.now();
    const endsAt = startedAt + sizes.streamSeconds * 1000;
    const directive = `[fake:stream=${sizes.streamSeconds}@${sizes.tokensPerSecond}]`;

    await Promise.all(
      ids.map((id, index) => sendText(server, id, `${titles[index]} ${directive}`)),
    );
    await sleep(sizes.warmupSeconds * 1000);

    const heapA = await warmedUp(a);
    const heapB = await warmedUp(b);
    const catchup = sleep(startedAt + sizes.offlineAtSeconds * 1000 - Date.now()).then(() =>
      runCatchup(b, reference, server, sizes.offlineSeconds),
    );
    const [switching, caughtUp] = await Promise.all([
      runSwitchCycles(a, titles, sizes.cycles, endsAt),
      catchup,
    ]);

    await sleep(endsAt - Date.now());
    await waitUntil(() => allIdle(server, ids), END_TIMEOUT_MS, "every stream to finish");

    return {
      sessions: sizes.sessions,
      seconds: (Date.now() - startedAt) / 1000,
      rssKib: rss.stop(),
      clients: { a: await clientStream(a, heapA), b: await clientStream(b, heapB) },
      switching,
      catchup: caughtUp,
    };
  } finally {
    rss.stop();
    reference.stop();
    await a.close();
    await b.close();
  }
}
