import { mkdtemp, rm } from "node:fs/promises";
import { homedir } from "node:os";
import { join } from "node:path";

import { withDataDir } from "./bench-data-dir.ts";
import {
  abortedSearches,
  cpuMs,
  openChat,
  search,
  untilIndexed,
  type Answer,
} from "./bench-search-calls.ts";
import { COMMON, RARE, writeRepo } from "./bench-search-repo.ts";
import { sampleRssEvery, sampleRssKib } from "./bench-server-rss.ts";
import { startZenro, type Artifacts, type ZenroServer } from "./bench-server.ts";
import { sleep } from "./bench-stats.ts";

export type { Answer } from "./bench-search-calls.ts";

/* a scan aborted past the index wait is running git, not still waiting */
const ABORT_AFTER_MS = 350;
const IDLE_WINDOW_MS = 5_000;

export type SearchSizes = { files: number; queries: number; aborts: number };

export type ProjectSearchResult = {
  files: number;
  first: Answer;
  common: Answer[];
  rare: Answer[];
  /* RSS growth during searches once the index is built */
  rssGrowthKib: number;
  /* server RSS after the index is built minus before it */
  indexRssKib: number;
  /* first search until the warm call says ready */
  buildMs: number;
  /* server CPU spent over a quiet window with the index live */
  idleCpuMs: number;
  idleWindowMs: number;
  /* git processes still alive under the server after an aborted search */
  orphans: number;
  aborts: number;
};

async function measure(server: ZenroServer, chat: string, sizes: SearchSizes) {
  const common: Answer[] = [];
  const rare: Answer[] = [];

  for (let at = 0; at < sizes.queries; at += 1) {
    common.push(await search(server, chat, `${COMMON}(item_${at}`));
    common.push(await search(server, chat, COMMON));
    rare.push(await search(server, chat, RARE));
  }

  return { common, rare };
}

/* S26: one fresh server, one committed repo under HOME, no browser */
export async function runProjectSearch(
  artifacts: Artifacts,
  sizes: SearchSizes,
): Promise<ProjectSearchResult> {
  const repo = await mkdtemp(join(homedir(), ".zenro-bench-"));

  try {
    console.log(`bench: S26 writing a ${sizes.files.toLocaleString("en")}-file repo`);
    await writeRepo(repo, sizes.files);

    return await withDataDir(async (data) => {
      const server = await startZenro(artifacts, data, []);

      try {
        const chat = await openChat(server, repo);
        const before = await sampleRssKib(server.pid);

        console.log("bench: S26 first search, then the index builds");

        const started = performance.now();
        const first = await search(server, chat, COMMON);
        const built = untilIndexed(server, chat);
        const orphans = await abortedSearches(server, chat, sizes.aborts, ABORT_AFTER_MS);
        const buildMs = (await built) - started;

        await sleep(1_000);

        const indexed = await sampleRssKib(server.pid);
        const sampler = sampleRssEvery(server.pid, 10);

        console.log("bench: S26 searching with the index");

        const { common, rare } = await measure(server, chat, sizes);
        const peak = Math.max(indexed, ...sampler.stop());
        const cpuBefore = await cpuMs(server.pid);

        await sleep(IDLE_WINDOW_MS);

        return {
          files: sizes.files,
          first,
          common,
          rare,
          rssGrowthKib: peak - indexed,
          indexRssKib: indexed - before,
          buildMs,
          idleCpuMs: (await cpuMs(server.pid)) - cpuBefore,
          idleWindowMs: IDLE_WINDOW_MS,
          orphans,
          aborts: sizes.aborts,
        };
      } finally {
        await server.stop();
      }
    });
  } finally {
    await rm(repo, { recursive: true, force: true });
  }
}
