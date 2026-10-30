import { execFile } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync } from "node:fs";
import { mkdir, mkdtemp, rename, rm, writeFile } from "node:fs/promises";
import { dirname, isAbsolute, join, resolve } from "node:path";

import { git, gitBuffer } from "./shell-run.ts";
import type { TaskSpec } from "./task-spec.ts";
import { readTextIfExists, writeAtomic } from "./run-store.ts";

export type RepoRoots = { work: string; markhorRoot: string };

const BENCH_IDENTITY = {
  GIT_AUTHOR_NAME: "agent-bench",
  GIT_AUTHOR_EMAIL: "agent-bench@localhost",
  GIT_COMMITTER_NAME: "agent-bench",
  GIT_COMMITTER_EMAIL: "agent-bench@localhost",
};

async function hasCommit(repo: string, commit: string): Promise<boolean> {
  try {
    await git(repo, ["cat-file", "-e", `${commit}^{commit}`]);
    return true;
  } catch {
    return false;
  }
}

/* the full-history source; never shown to agents */
export async function sourceRepo(roots: RepoRoots, task: TaskSpec): Promise<string> {
  if (task.source.kind === "local") {
    const path = task.source.path;

    return isAbsolute(path) ? path : resolve(roots.markhorRoot, path);
  }

  const name = createHash("sha256").update(task.source.url).digest("hex").slice(0, 16);
  const dir = join(roots.work, "sources", name);

  if (!existsSync(join(dir, ".git"))) {
    await mkdir(dirname(dir), { recursive: true });
    await git(dirname(dir), ["clone", "--quiet", "--no-checkout", task.source.url, dir]);
  }

  if (!(await hasCommit(dir, task.gold))) {
    await git(dir, ["fetch", "--quiet", "origin", task.gold]);
  }

  return dir;
}

export function baseRepoPath(roots: RepoRoots, plan: string, task: string): string {
  return join(roots.work, plan, "repos", task);
}

const preparing = new Map<string, Promise<string>>();

async function buildBaseRepo(roots: RepoRoots, task: TaskSpec, dir: string): Promise<string> {
  const marker = `${dir}.ready`;

  if ((await readTextIfExists(marker)) !== null && existsSync(join(dir, ".git"))) {
    return dir;
  }

  const source = await sourceRepo(roots, task);
  const build = `${dir}.build-${process.pid}`;
  const tarPath = `${build}.tar`;

  await rm(build, { recursive: true, force: true });
  await mkdir(build, { recursive: true });
  await writeFile(tarPath, await gitBuffer(source, ["archive", "--format=tar", task.base]));
  await git(build, ["init", "--quiet", "--initial-branch=main"]);
  await extractTar(tarPath, build);
  await rm(tarPath, { force: true });
  await commitAll(build, `task ${task.id}`);
  await rm(dir, { recursive: true, force: true });
  await rename(build, dir);
  await writeAtomic(marker, `${(await git(dir, ["rev-parse", "HEAD"])).trim()}\n`);

  return dir;
}

/* base tree as one commit, no history; built once */
export function prepareBaseRepo(roots: RepoRoots, plan: string, task: TaskSpec): Promise<string> {
  const dir = baseRepoPath(roots, plan, task.id);
  const known = preparing.get(dir);

  if (known !== undefined) {
    return known;
  }

  const built = buildBaseRepo(roots, task, dir);

  preparing.set(dir, built);
  built.catch(() => preparing.delete(dir));

  return built;
}

async function extractTar(tarPath: string, dir: string): Promise<void> {
  await new Promise<void>((done, fail) => {
    execFile("tar", ["-xf", tarPath, "-C", dir], { timeout: 10 * 60_000 }, (error) =>
      error ? fail(error) : done(),
    );
  });
}

/* working tree vs base, untracked included, real index untouched */
export async function diffAgainst(folder: string, base: string, scratch: string): Promise<string> {
  const index = join(scratch, `index-${Date.now()}`);
  const env = { GIT_INDEX_FILE: index };

  await mkdir(scratch, { recursive: true });

  try {
    await git(folder, ["read-tree", base], env);
    await git(folder, ["add", "-A"], env);

    return await git(folder, ["diff", "--cached", "--binary", base], env);
  } finally {
    await rm(index, { force: true });
  }
}

export function patchFileCount(patch: string): number {
  return patch.split("\n").filter((line) => line.startsWith("diff --git ")).length;
}

export async function cloneForGrade(baseRepo: string, parent: string): Promise<string> {
  await mkdir(parent, { recursive: true });

  const dir = await mkdtemp(join(parent, "grade-"));

  await git(parent, ["clone", "--quiet", baseRepo, dir]);

  return dir;
}

/* false when the patch does not apply */
export async function applyPatch(
  dir: string,
  patchPath: string,
  patch: string,
  skip: readonly string[] = [],
): Promise<boolean> {
  if (patch.trim() === "") {
    return true;
  }

  const excluded = skip.map((path) => `--exclude=${path}`);

  try {
    await git(dir, ["apply", "--binary", "--whitespace=nowarn", ...excluded, patchPath]);
    return true;
  } catch {
    return false;
  }
}

export async function applyHeldOut(source: string, task: TaskSpec, dir: string): Promise<void> {
  for (const path of task.heldOut) {
    const content = await gitBuffer(source, ["show", `${task.gold}:${path}`]);
    const target = join(dir, path);

    await mkdir(dirname(target), { recursive: true });
    await writeFile(target, content);
  }
}

export async function goldPatch(source: string, task: TaskSpec): Promise<string> {
  const excluded = task.heldOut.map((path) => `:(exclude)${path}`);

  return git(source, ["diff", "--binary", task.base, task.gold, "--", ".", ...excluded]);
}

export async function commitAll(dir: string, message: string): Promise<void> {
  await git(dir, ["add", "-A"]);
  await git(
    dir,
    [
      "-c",
      "commit.gpgsign=false",
      "commit",
      "--quiet",
      "--no-verify",
      "--allow-empty",
      "-m",
      message,
    ],
    BENCH_IDENTITY,
  );
}
