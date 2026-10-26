import { execFile } from "node:child_process";
import { mkdir, readdir, realpath, stat } from "node:fs/promises";
import { join } from "node:path";
import { promisify } from "node:util";

import { call, uuidV7 } from "./bench-api.ts";
import { withDataDir } from "./bench-data-dir.ts";
import { makeRepo } from "./bench-repo.ts";
import { withServer, type Artifacts, type ZenroServer } from "./bench-server.ts";

const run = promisify(execFile);
const REPO_FILES = 10_000;

export type FanOutWorld = {
  server: ZenroServer;
  project: string;
  dataDir: string;
};

/* the first commit gives worktrees a base */
async function commitAll(repo: string): Promise<void> {
  const git = (args: string[]) =>
    run("git", [
      "-C",
      repo,
      "-c",
      "user.name=Bench",
      "-c",
      "user.email=bench@zenro.invalid",
      ...args,
    ]);

  await git(["add", "-A"]);
  await git(["commit", "-q", "-m", "seed"]);
}

export function withFanOutWorld<T>(
  artifacts: Artifacts,
  use: (world: FanOutWorld) => Promise<T>,
): Promise<T> {
  return withDataDir(async (dir) => {
    const root = await realpath(dir);
    const home = join(root, "home");
    const repo = join(home, "site");
    const dataDir = join(root, "data");

    await mkdir(repo, { recursive: true });
    await makeRepo(repo, REPO_FILES);
    await commitAll(repo);
    await mkdir(dataDir);

    return withServer(
      artifacts,
      async (server) => {
        const project = uuidV7();

        await call(server, "POST", "/v1/projects/open", {
          project_id: project,
          path: repo,
          default_harness: "fake",
        });

        return use({ server, project, dataDir });
      },
      dataDir,
      { HOME: home },
    );
  });
}

export type GroupSpec = {
  placement: "worktree" | "in_folder";
  count: number;
  /* an open, empty chat that becomes target 0 */
  origin?: string;
  attachments?: readonly string[];
};

export function groupBody(project: string, spec: GroupSpec): Record<string, unknown> {
  const targets = Array.from({ length: spec.count }, (_, index) => ({
    conversation_id: index === 0 && spec.origin !== undefined ? spec.origin : uuidV7(),
    command_id: uuidV7(),
    harness: "fake",
    model: null,
    effort: null,
    permission_mode: spec.placement === "in_folder" ? "ask" : null,
  }));

  return {
    group_id: uuidV7(),
    text: "Compare these approaches",
    project_id: project,
    placement: spec.placement,
    targets,
    ...(spec.attachments !== undefined && { attachments: spec.attachments }),
  };
}

export async function openChat(server: ZenroServer, project: string): Promise<string> {
  const id = uuidV7();

  await call(server, "POST", "/v1/conversations", {
    conversation_id: id,
    project_id: project,
    mode: "in_folder",
  });

  return id;
}

export async function storedBytes(dir: string): Promise<number> {
  let total = 0;

  for (const entry of await readdir(dir, { withFileTypes: true })) {
    const path = join(dir, entry.name);

    total += entry.isDirectory() ? await storedBytes(path) : (await stat(path)).size;
  }

  return total;
}
