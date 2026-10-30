import type { Browser } from "playwright";

import { createConversation } from "./bench-api.ts";
import { withClient, type BenchClient } from "./bench-browser.ts";
import { withDataDir } from "./bench-data-dir.ts";
import { makeRepo, mentionQueries } from "./bench-repo.ts";
import { sampleRssKib } from "./bench-server-rss.ts";
import { withServer, type Artifacts, type MarkhorServer } from "./bench-server.ts";
import { repeat } from "./bench-stats.ts";
import type { KeyPaint } from "./page-probe.ts";
import { timeKey } from "./scenario-composer.ts";

export type MentionSizes = { files: number; queries: number; coldRuns: number };

export type MentionResult = {
  files: number;
  cold: KeyPaint[];
  warm: KeyPaint[];
  /* /files requests while the warm queries ran */
  warmRequests: number;
  listingBytes: number;
  cutNote: string | null;
  rssKib: number;
};

const BOX = ".composer-input";

async function firstRows(client: BenchClient): Promise<KeyPaint> {
  await client.page.click(BOX);
  await client.page.fill(BOX, "");

  return timeKey(client.page, { wait: { kind: "rows", query: "" }, endsOn: "input" }, () =>
    client.page.keyboard.press("@"),
  );
}

async function warmQueries(client: BenchClient, queries: readonly string[]): Promise<KeyPaint[]> {
  const { page } = client;
  const samples: KeyPaint[] = [];

  for (const query of queries) {
    await page.fill(BOX, `@${query.slice(0, -1)}`);
    samples.push(
      await timeKey(page, { wait: { kind: "answer", query }, endsOn: "input" }, () =>
        page.keyboard.type(query.slice(-1)),
      ),
    );
  }

  return samples;
}

export type MentionRepo = { repo: string; paths: string[] };

/* written once, shared by every engine */
export async function withMentionRepo<T>(
  files: number,
  use: (repo: MentionRepo) => Promise<T>,
): Promise<T> {
  return withDataDir(async (dir) => {
    console.log(`bench: S12 writing a ${files.toLocaleString("en")}-file repo`);

    return use({ repo: dir, paths: await makeRepo(dir, files) });
  });
}

async function warmRun(
  client: BenchClient,
  server: MarkhorServer,
  paths: readonly string[],
  queries: number,
) {
  const listedFrom = Date.now();

  await firstRows(client);

  const listingBytes = client.meter.bytesBetween(listedFrom, Date.now());
  const from = Date.now();
  const warm = await warmQueries(client, mentionQueries(paths, queries));
  const urls = client.meter.urlsBetween(from, Date.now());

  await client.page.fill(BOX, "@file");

  return {
    warm,
    warmRequests: urls.filter((url) => url.includes("/files")).length,
    listingBytes,
    cutNote: await client.page.locator(".composer-menu-note").first().textContent(),
    rssKib: await sampleRssKib(server.pid),
  };
}

/* S12: @ on a 100k-file repo, cold then warm */
export async function runMention(
  browser: Browser,
  artifacts: Artifacts,
  sizes: MentionSizes,
  { repo, paths }: MentionRepo,
): Promise<MentionResult> {
  return withDataDir(async (data) => {
    const made: { chat: string | null } = { chat: null };
    const cold = await repeat(sizes.coldRuns, () =>
      withServer(
        artifacts,
        async (server) => {
          made.chat ??= await createConversation(server, "Mention chat", repo);

          return withClient(browser, server, made.chat, firstRows);
        },
        data,
      ),
    );
    const warmOn = (chat: string) =>
      withServer(
        artifacts,
        (server) =>
          withClient(browser, server, chat, (client) =>
            warmRun(client, server, paths, sizes.queries),
          ),
        data,
      );

    if (made.chat === null) {
      throw new Error("no cold run made the mention chat");
    }

    return { files: paths.length, cold, ...(await warmOn(made.chat)) };
  });
}
