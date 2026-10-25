import { execFile } from "node:child_process";
import { mkdir, realpath, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { promisify } from "node:util";

import { call, uuidV7 } from "./bench-api.ts";
import { withDataDir } from "./bench-data-dir.ts";
import { makeRepo } from "./bench-repo.ts";
import { withServer, type Artifacts, type ZenroServer } from "./bench-server.ts";
import { repeat } from "./bench-stats.ts";

const run = promisify(execFile);
const GIT_MS = 600_000;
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

async function git(dir: string, args: string[]): Promise<void> {
  await run("git", ["-C", dir, ...args], { timeout: GIT_MS });
}

/* a repo with one commit on main and a local bare origin */
async function seedRepo(home: string, files: number): Promise<string> {
  const repo = join(home, "site");
  const bare = join(home, "remote.git");

  await mkdir(repo, { recursive: true });
  await mkdir(bare, { recursive: true });
  await writeFile(
    join(home, ".gitconfig"),
    "[user]\n\tname = Bench\n\temail = bench@zenro.invalid\n",
  );
  await makeRepo(repo, files);
  await git(repo, ["commit", "-q", "-m", "seed"]);
  await git(repo, ["branch", "-M", "main"]);
  await git(bare, ["init", "-q", "--bare", "-b", "main"]);
  await git(repo, ["remote", "add", "origin", bare]);
  await git(repo, ["push", "-q", "-u", "origin", "main"]);

  return repo;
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
async function firstProgress(server: ZenroServer, after: number, from: number): Promise<number> {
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

async function head(server: ZenroServer): Promise<number> {
  const info = await call(server, "GET", "/v1/environment");

  return typeof info === "object" && info !== null && "seq" in info && typeof info.seq === "number"
    ? info.seq
    : 0;
}

async function timed(work: () => Promise<unknown>): Promise<number> {
  const started = performance.now();

  await work();

  return performance.now() - started;
}

async function measure(server: ZenroServer, repo: string, sizes: GitSizes): Promise<GitResult> {
  await call(server, "POST", "/v1/projects/open", {
    project_id: uuidV7(),
    path: repo,
    default_harness: "fake",
  });

  const projects = await call(server, "GET", "/v1/projects");
  const project = JSON.stringify(projects).match(/"project_id":"([0-9a-f-]{36})"/)?.[1];

  if (project === undefined) {
    throw new Error("the bench project did not open");
  }

  const chat = uuidV7();

  await call(server, "POST", "/v1/conversations", {
    conversation_id: chat,
    project_id: project,
    mode: "in_folder",
    harness: "fake",
  });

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
  return withDataDir(async (root) => {
    const home = join(await realpath(root), "home");

    console.log(`bench: S23 writing a ${sizes.files.toLocaleString("en")}-file repo`);
    await mkdir(home, { recursive: true });

    const repo = await seedRepo(home, sizes.files);

    return withServer(artifacts, (server) => measure(server, repo, sizes), join(root, "data"), {
      HOME: home,
    });
  });
}
