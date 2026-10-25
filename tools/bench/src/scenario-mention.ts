import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { Browser } from "playwright";

import { createConversation } from "./bench-api.ts";
import { openClient, type BenchClient } from "./bench-browser.ts";
import { makeRepo, mentionQueries } from "./bench-repo.ts";
import { sampleRssKib, startZenro, type Artifacts } from "./bench-server.ts";
import type { KeyPaint } from "./page-composer.ts";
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
  const dir = await mkdtemp(join(tmpdir(), "zenro-bench-repo-"));

  try {
    console.log(`bench: S12 writing a ${files.toLocaleString("en")}-file repo`);

    return await use({ repo: dir, paths: await makeRepo(dir, files) });
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
}

/* S12: @ on a 100k-file repo, cold then warm */
export async function runMention(
  browser: Browser,
  artifacts: Artifacts,
  sizes: MentionSizes,
  { repo, paths }: MentionRepo,
): Promise<MentionResult> {
  const dir = await mkdtemp(join(tmpdir(), "zenro-bench-mention-"));
  const data = join(dir, "data");

  try {
    const cold: KeyPaint[] = [];
    let chat = "";

    for (let run = 0; run < sizes.coldRuns; run += 1) {
      const server = await startZenro(artifacts, data);

      try {
        chat ||= await createConversation(server, "Mention chat", repo);

        const client = await openClient(browser, server, chat);

        try {
          cold.push(await firstRows(client));
        } finally {
          await client.close();
        }
      } finally {
        await server.stop();
      }
    }

    const server = await startZenro(artifacts, data);

    try {
      const client = await openClient(browser, server, chat);

      try {
        const listedFrom = Date.now();

        await firstRows(client);

        const listingBytes = client.meter.bytesBetween(listedFrom, Date.now());
        const from = Date.now();
        const warm = await warmQueries(client, mentionQueries(paths, sizes.queries));
        const urls = client.meter.urlsBetween(from, Date.now());

        await client.page.fill(BOX, "@file");

        return {
          files: paths.length,
          cold,
          warm,
          warmRequests: urls.filter((url) => url.includes("/files")).length,
          listingBytes,
          cutNote: await client.page.locator(".composer-menu-note").first().textContent(),
          rssKib: await sampleRssKib(server.pid),
        };
      } finally {
        await client.close();
      }
    } finally {
      await server.stop();
    }
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
}
