import { execFile } from "node:child_process";
import { mkdir, realpath, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { promisify } from "node:util";

import { call, uuidV7 } from "./bench-api.ts";
import { withDataDir } from "./bench-data-dir.ts";
import { withServer, type Artifacts, type ZenroServer } from "./bench-server.ts";

const run = promisify(execFile);

export type Typer = { send(text: string): Promise<void> };

export type TerminalWorld = {
  server: ZenroServer;
  /* opens a terminal in the chat's folder and returns its id and a typer */
  open(): Promise<{ id: string; typer: Typer }>;
};

function appliedOf(reply: unknown): boolean {
  return typeof reply === "object" && reply !== null && Reflect.get(reply, "applied") === true;
}

/* numbered writes from one client, as the web pane sends them */
function typerFor(server: ZenroServer, terminal: string): Typer {
  const clientId = uuidV7();
  let seq = 0;

  return {
    async send(text) {
      const reply = await call(server, "POST", `/v1/terminals/${terminal}/input`, {
        client_id: clientId,
        seq,
        data: Buffer.from(text).toString("base64"),
      });

      if (!appliedOf(reply)) {
        throw new Error(`terminal input ${seq} was not applied: ${JSON.stringify(reply)}`);
      }

      seq += 1;
    },
  };
}

export async function seedRepo(dir: string): Promise<void> {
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
  await git(["add", "-A"]);
  await git(["commit", "-q", "-m", "seed"]);
}

async function inFolderChat(server: ZenroServer, repo: string): Promise<string> {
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

/* SHELL=/bin/sh keeps the user's rc files out of the numbers */
export function withTerminalWorld<T>(
  artifacts: Artifacts,
  use: (world: TerminalWorld) => Promise<T>,
): Promise<T> {
  return withDataDir(async (dir) => {
    const root = await realpath(dir);
    const home = join(root, "home");
    const repo = join(home, "site");

    await seedRepo(repo);
    await mkdir(join(root, "data"));

    return withServer(
      artifacts,
      async (server) => {
        const chat = await inFolderChat(server, repo);

        return use({
          server,
          async open() {
            const id = uuidV7();

            await call(server, "POST", `/v1/conversations/${chat}/terminals`, {
              terminal_id: id,
              cols: 80,
              rows: 24,
            });

            return { id, typer: typerFor(server, id) };
          },
        });
      },
      join(root, "data"),
      { HOME: home, SHELL: "/bin/sh" },
    );
  });
}
