import { execFile } from "node:child_process";
import { mkdir, readFile, realpath, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { promisify } from "node:util";

import { call, uuidV7 } from "./bench-api.ts";
import { withDataDir } from "./bench-data-dir.ts";
import { withServer, type Artifacts, type ZenroServer } from "./bench-server.ts";
import { installFakeGh, type FakeGh } from "./scenario-prs-data.ts";

const run = promisify(execFile);

export type FakeGhServer = { server: ZenroServer; gh: FakeGh; project: string };

/* non-empty lines of a log; a missing log counts zero */
export async function countLines(file: string): Promise<number> {
  const text = await readFile(file, "utf8").catch(() => "");

  return text.split("\n").filter((line) => line.length > 0).length;
}

/* gh names the repo from this remote */
async function seedRepo(dir: string): Promise<string> {
  const git = (args: string[]) =>
    run("git", [
      "-C",
      dir,
      "-c",
      "user.name=Bench",
      "-c",
      "user.email=bench@zenro.invalid",
      ...args,
    ]);

  await mkdir(dir, { recursive: true });
  await writeFile(join(dir, "README.md"), "bench\n");
  await git(["init", "-q", "-b", "main"]);
  await git(["remote", "add", "origin", "https://github.com/zain/site.git"]);
  await git(["add", "-A"]);
  await git(["commit", "-q", "-m", "seed"]);

  return dir;
}

async function openProject(server: ZenroServer, repo: string): Promise<string> {
  const id = uuidV7();

  await call(server, "POST", "/v1/projects/open", {
    project_id: id,
    path: repo,
    default_harness: "fake",
  });

  return id;
}

/* a server whose gh is the fake, with the repo opened as a project */
export async function withFakeGhServer<T>(
  artifacts: Artifacts,
  scripts: { gh: string; write?: string },
  use: (context: FakeGhServer) => Promise<T>,
): Promise<T> {
  return withDataDir(async (dir) => {
    const root = await realpath(dir);
    const home = join(root, "home");
    const gh = await installFakeGh(root, scripts.gh, scripts.write ?? null);
    const repo = await seedRepo(join(home, "site"));
    const env = {
      HOME: home,
      PATH: `${gh.bin}:${process.env.PATH ?? ""}`,
      FAKE_GH_DIR: gh.state,
    };

    await mkdir(join(root, "data"));

    return withServer(
      artifacts,
      async (server) => use({ server, gh, project: await openProject(server, repo) }),
      join(root, "data"),
      env,
    );
  });
}
