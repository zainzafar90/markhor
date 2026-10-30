import { readFile } from "node:fs/promises";

import { openProject } from "./bench-project-api.ts";
import type { Artifacts, MarkhorServer } from "./bench-server.ts";
import { gitIn, seedReadmeRepo, withHomeServer } from "./bench-world.ts";
import { installFakeGh, type FakeGh } from "./scenario-prs-data.ts";

export type FakeGhServer = { server: MarkhorServer; gh: FakeGh; project: string };

/* non-empty lines of a log; a missing log counts zero */
export async function countLines(file: string): Promise<number> {
  const text = await readFile(file, "utf8").catch(() => "");

  return text.split("\n").filter((line) => line.length > 0).length;
}

/* a server whose gh is the fake, with the repo opened as a project */
export async function withFakeGhServer<T>(
  artifacts: Artifacts,
  scripts: { gh: string; write?: string },
  use: (context: FakeGhServer) => Promise<T>,
): Promise<T> {
  return withHomeServer(
    artifacts,
    {
      async seed({ root, repo }) {
        const gh = await installFakeGh(root, scripts.gh, scripts.write ?? null);

        await seedReadmeRepo(repo);
        /* gh names the repo from this remote */
        await gitIn(repo, ["remote", "add", "origin", "https://github.com/zain/site.git"]);

        return gh;
      },
      env: (_dirs, gh) => ({
        PATH: `${gh.bin}:${process.env.PATH ?? ""}`,
        FAKE_GH_DIR: gh.state,
      }),
    },
    async ({ server, repo, seeded: gh }) =>
      use({ server, gh, project: await openProject(server, repo) }),
  );
}
