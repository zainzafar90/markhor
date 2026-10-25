import { execFile } from "node:child_process";
import { mkdtemp, rm } from "node:fs/promises";
import { homedir } from "node:os";
import { join } from "node:path";
import { promisify } from "node:util";

import { call, uuidV7 } from "./bench-api.ts";
import { withDataDir } from "./bench-data-dir.ts";
import { COMMON, RARE, writeRepo } from "./bench-search-repo.ts";
import { sampleRssEvery, sampleRssKib } from "./bench-server-rss.ts";
import { startZenro, type Artifacts, type ZenroServer } from "./bench-server.ts";
import { sleep } from "./bench-stats.ts";

const run = promisify(execFile);
const ABORT_AFTER_MS = 15;
const SETTLE_AFTER_ABORT_MS = 400;

export type SearchSizes = { files: number; queries: number; aborts: number };

export type Answer = {
  ms: number;
  bytes: number;
  capped: boolean;
  partial: boolean;
  files: number;
};

export type ProjectSearchResult = {
  files: number;
  first: Answer;
  common: Answer[];
  rare: Answer[];
  rssGrowthKib: number;
  /* git processes still alive under the server after an aborted search */
  orphans: number;
  aborts: number;
};

async function openChat(server: ZenroServer, repo: string): Promise<string> {
  const project = uuidV7();
  const chat = uuidV7();

  await call(server, "POST", "/v1/projects/open", {
    project_id: project,
    path: repo,
    default_harness: "fake",
  });
  await call(server, "POST", "/v1/conversations", {
    conversation_id: chat,
    project_id: project,
    mode: "in_folder",
  });

  return chat;
}

function searchUrl(server: ZenroServer, chat: string, query: string): string {
  return `${server.origin}/v1/conversations/${chat}/project-search?${new URLSearchParams({ q: query })}`;
}

async function search(server: ZenroServer, chat: string, query: string): Promise<Answer> {
  const started = performance.now();
  const response = await fetch(searchUrl(server, chat, query), {
    headers: { Authorization: `Bearer ${server.token}` },
    signal: AbortSignal.timeout(20_000),
  });
  const text = await response.text();
  const elapsed = performance.now() - started;

  if (!response.ok) {
    throw new Error(`project search ${query}: HTTP ${response.status}: ${text.slice(0, 300)}`);
  }

  const body = JSON.parse(text) as { files: unknown[]; capped: boolean; partial: boolean };

  return {
    ms: elapsed,
    bytes: Buffer.byteLength(text),
    capped: body.capped,
    partial: body.partial,
    files: body.files.length,
  };
}

/* children of the server whose command line says git */
async function gitChildren(pid: number): Promise<number> {
  try {
    const { stdout } = await run("pgrep", ["-P", String(pid), "-l"]);

    return stdout.split("\n").filter((line) => line.includes("git")).length;
  } catch {
    return 0;
  }
}

/* abort a full-scan search mid-flight, then count git left behind */
async function abortedSearches(server: ZenroServer, chat: string, times: number): Promise<number> {
  let orphans = 0;

  for (let at = 0; at < times; at += 1) {
    const controller = new AbortController();
    const pending = fetch(searchUrl(server, chat, `${RARE}-never-${at}`), {
      headers: { Authorization: `Bearer ${server.token}` },
      signal: controller.signal,
    }).catch(() => null);

    await sleep(ABORT_AFTER_MS);
    controller.abort();
    await pending;
    await sleep(SETTLE_AFTER_ABORT_MS);
    orphans += await gitChildren(server.pid);
  }

  return orphans;
}

async function measure(server: ZenroServer, chat: string, sizes: SearchSizes) {
  const first = await search(server, chat, COMMON);
  const common: Answer[] = [];
  const rare: Answer[] = [];

  for (let at = 0; at < sizes.queries; at += 1) {
    common.push(await search(server, chat, `${COMMON}(item_${at}`));
    common.push(await search(server, chat, COMMON));
    rare.push(await search(server, chat, RARE));
  }

  return { first, common, rare };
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
        const sampler = sampleRssEvery(server.pid, 10);

        console.log("bench: S26 searching");

        const { first, common, rare } = await measure(server, chat, sizes);
        const orphans = await abortedSearches(server, chat, sizes.aborts);
        const peak = Math.max(before, ...sampler.stop());

        return {
          files: sizes.files,
          first,
          common,
          rare,
          rssGrowthKib: peak - before,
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
