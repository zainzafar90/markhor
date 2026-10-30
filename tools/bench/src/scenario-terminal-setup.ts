import { execFile } from "node:child_process";
import { promisify } from "node:util";

import { call, uuidV7 } from "./bench-api.ts";
import { openChat, openProject } from "./bench-project-api.ts";
import type { Artifacts, MarkhorServer } from "./bench-server.ts";
import { seedReadmeRepo, withHomeServer } from "./bench-world.ts";

const run = promisify(execFile);

export type Typer = { send(text: string): Promise<void> };

export type TerminalWorld = {
  server: MarkhorServer;
  open(): Promise<{ id: string; typer: Typer }>;
};

function appliedOf(reply: unknown): boolean {
  return typeof reply === "object" && reply !== null && Reflect.get(reply, "applied") === true;
}

/* numbered writes from one client */
function typerFor(server: MarkhorServer, terminal: string): Typer {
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

/* the host token has no terminal switch; a paired device with it on does */
async function terminalDevice(
  artifacts: Artifacts,
  dataDir: string,
  server: MarkhorServer,
): Promise<MarkhorServer> {
  const markhor = (args: readonly string[]) =>
    run(artifacts.markhor, [...args, "--data-dir", dataDir]).then((done) => done.stdout.trim());
  const token = await markhor(["device", "add", "bench-terminal"]);
  const listed = await markhor(["device", "list"]);
  const id = listed
    .split("\n")
    .find((line) => line.includes("\tbench-terminal\t"))
    ?.split("\t")[0];

  if (id === undefined) {
    throw new Error(`device list has no bench-terminal: ${listed}`);
  }

  await markhor(["device", "terminal", id, "on"]);

  return { ...server, token };
}

/* /bin/sh keeps rc files out of timings */
export function withTerminalWorld<T>(
  artifacts: Artifacts,
  use: (world: TerminalWorld) => Promise<T>,
): Promise<T> {
  return withHomeServer(
    artifacts,
    {
      seed: ({ repo }) => seedReadmeRepo(repo),
      env: () => ({ SHELL: "/bin/sh" }),
    },
    async ({ server: host, repo, dataDir }) => {
      const server = await terminalDevice(artifacts, dataDir, host);
      const chat = await openChat(server, await openProject(server, repo));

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
  );
}
