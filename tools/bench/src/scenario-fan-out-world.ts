import { readdir, stat } from "node:fs/promises";
import { join } from "node:path";

import { uuidV7 } from "./bench-api.ts";
import { openProject } from "./bench-project-api.ts";
import { makeRepo } from "./bench-repo.ts";
import type { Artifacts, MarkhorServer } from "./bench-server.ts";
import { commitAll, withHomeServer } from "./bench-world.ts";

const REPO_FILES = 10_000;

export type FanOutWorld = {
  server: MarkhorServer;
  project: string;
  dataDir: string;
};

export function withFanOutWorld<T>(
  artifacts: Artifacts,
  use: (world: FanOutWorld) => Promise<T>,
): Promise<T> {
  return withHomeServer(
    artifacts,
    {
      async seed({ repo }) {
        await makeRepo(repo, REPO_FILES);
        await commitAll(repo);
      },
    },
    async ({ server, dataDir, repo }) =>
      use({ server, project: await openProject(server, repo), dataDir }),
  );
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

export async function storedBytes(dir: string): Promise<number> {
  let total = 0;

  for (const entry of await readdir(dir, { withFileTypes: true })) {
    const path = join(dir, entry.name);

    total += entry.isDirectory() ? await storedBytes(path) : (await stat(path)).size;
  }

  return total;
}
