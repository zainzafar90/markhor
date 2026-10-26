import { execFile } from "node:child_process";
import { mkdir, realpath, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { promisify } from "node:util";

import { withDataDir } from "./bench-data-dir.ts";
import { withServer, type Artifacts, type ZenroServer } from "./bench-server.ts";

const run = promisify(execFile);
const GIT_TIMEOUT_MS = 900_000;
const IDENTITY = ["-c", "user.name=Bench", "-c", "user.email=bench@zenro.invalid"];

export async function gitIn(repo: string, args: readonly string[]): Promise<void> {
  await run("git", ["-C", repo, ...IDENTITY, ...args], { timeout: GIT_TIMEOUT_MS });
}

/* the first commit gives worktrees a base */
export async function commitAll(repo: string, message = "seed"): Promise<void> {
  await gitIn(repo, ["add", "-A"]);
  await gitIn(repo, ["commit", "-q", "-m", message]);
}

/* a repo of one committed file on main */
export async function seedReadmeRepo(repo: string): Promise<void> {
  await mkdir(repo, { recursive: true });
  await writeFile(join(repo, "README.md"), "bench\n");
  await gitIn(repo, ["init", "-q", "-b", "main"]);
  await commitAll(repo);
}

/* the server only opens folders under HOME */
export type HomeDirs = { root: string; home: string; repo: string; dataDir: string };

export type HomeWorld<Seeded> = HomeDirs & { server: ZenroServer; seeded: Seeded };

export type HomeSetup<Seeded> = {
  seed(dirs: HomeDirs): Promise<Seeded>;
  env?(dirs: HomeDirs, seeded: Seeded): Readonly<Record<string, string>>;
};

/* a server on fresh dirs with HOME set; seed fills the repo first */
export function withHomeServer<Seeded, T>(
  artifacts: Artifacts,
  setup: HomeSetup<Seeded>,
  use: (world: HomeWorld<Seeded>) => Promise<T>,
): Promise<T> {
  return withDataDir(async (scratch) => {
    const root = await realpath(scratch);
    const home = join(root, "home");
    const dirs: HomeDirs = { root, home, repo: join(home, "site"), dataDir: join(root, "data") };

    await mkdir(dirs.repo, { recursive: true });
    await mkdir(dirs.dataDir);

    const seeded = await setup.seed(dirs);
    const env = { HOME: home, ...setup.env?.(dirs, seeded) };

    return withServer(artifacts, (server) => use({ ...dirs, server, seeded }), dirs.dataDir, env);
  });
}
