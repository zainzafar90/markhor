import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";

import { call } from "./bench-api.ts";
import { openRepoChat } from "./bench-project-api.ts";
import { makeRepo } from "./bench-repo.ts";
import type { Artifacts, MarkhorServer } from "./bench-server.ts";
import { repeat, timed } from "./bench-stats.ts";
import { commitAll, gitIn, withHomeServer } from "./bench-world.ts";

const DIRTY_FILES = 20;
const WARMUPS = 3;

export type GitSizes = { files: number; statusReads: number; refreshes: number; actions: number };

export type GitResult = {
  files: number;
  /* GET git/status, local read, dirty tree */
  statusMs: number[];
  /* POST git/refresh against a local bare remote */
  refreshMs: number[];
  /* a quick status read taken while a refresh is in flight */
  statusDuringRefreshMs: number[];
  /* POST commit sent → first git.progress on /v1/events */
  firstProgressMs: number[];
};

/* a repo with one commit on main and a local bare origin */
async function seedRepo(home: string, repo: string, files: number): Promise<void> {
  const bare = join(home, "remote.git");

  await mkdir(bare, { recursive: true });
  /* the server's own commits read the identity from HOME */
  await writeFile(
    join(home, ".gitconfig"),
    "[user]\n\tname = Bench\n\temail = bench@markhor.invalid\n",
  );
  await makeRepo(repo, files);
  await commitAll(repo);
  await gitIn(repo, ["branch", "-M", "main"]);
  await gitIn(bare, ["init", "-q", "--bare", "-b", "main"]);
  await gitIn(repo, ["remote", "add", "origin", bare]);
  await gitIn(repo, ["push", "-q", "-u", "origin", "main"]);
}

async function dirty(repo: string, count: number, tag: string): Promise<void> {
  for (let at = 0; at < count; at += 1) {
    await writeFile(
      join(repo, `pkg-0/mod-0/file-${at % 10}.ts`),
      `export const v = "${tag}${at}";\n`,
    );
  }
}

/* resolves with the ms from `from` to the first git.progress row */
async function firstProgress(server: MarkhorServer, after: number, from: number): Promise<number> {
  const stop = new AbortController();
  const response = await fetch(`${server.origin}/v1/events?after=${after}`, {
    headers: { Authorization: `Bearer ${server.token}` },
    signal: stop.signal,
  });
  const reader = response.body?.getReader();

  if (reader === undefined) {
    throw new Error("the event stream has no body");
  }

  const decoder = new TextDecoder();
  let seen = "";

  try {
    for (;;) {
      const { done, value } = await reader.read();

      if (done) {
        throw new Error("the event stream ended before a git.progress row");
      }

      seen += decoder.decode(value, { stream: true });

      if (seen.includes("git.progress")) {
        return performance.now() - from;
      }
    }
  } finally {
    stop.abort();
  }
}

async function head(server: MarkhorServer): Promise<number> {
  const info = await call(server, "GET", "/v1/environment");

  return typeof info === "object" && info !== null && "seq" in info && typeof info.seq === "number"
    ? info.seq
    : 0;
}

async function measure(server: MarkhorServer, repo: string, sizes: GitSizes): Promise<GitResult> {
  const chat = await openRepoChat(server, repo);

  const status = () => call(server, "GET", `/v1/conversations/${chat}/git/status`);
  const refresh = () => call(server, "POST", `/v1/conversations/${chat}/git/refresh`, {});

  await dirty(repo, DIRTY_FILES, "a");
  await repeat(WARMUPS, status);

  const statusMs = await repeat(sizes.statusReads, () => timed(status));
  const refreshMs = await repeat(sizes.refreshes, () => timed(refresh));
  const statusDuringRefreshMs = await repeat(sizes.refreshes, async () => {
    const slow = refresh();
    const read = await timed(status);

    await slow;

    return read;
  });
  const firstProgressMs = await repeat(sizes.actions, async (at) => {
    await dirty(repo, 1, `c${at}-`);

    const after = await head(server);
    const from = performance.now();
    const seen = firstProgress(server, after, from);

    await call(server, "POST", `/v1/conversations/${chat}/git/commit`, { confirmed: true });

    return seen;
  });

  return { files: sizes.files, statusMs, refreshMs, statusDuringRefreshMs, firstProgressMs };
}

/* S23 on a 10k-file repo with a local bare origin */
export async function runGit(artifacts: Artifacts, sizes: GitSizes): Promise<GitResult> {
  console.log(`bench: S23 writing a ${sizes.files.toLocaleString("en")}-file repo`);

  return withHomeServer(
    artifacts,
    { seed: ({ home, repo }) => seedRepo(home, repo, sizes.files) },
    ({ server, repo }) => measure(server, repo, sizes),
  );
}
