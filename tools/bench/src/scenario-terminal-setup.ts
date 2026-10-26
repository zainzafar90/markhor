import { call, uuidV7 } from "./bench-api.ts";
import { openChat, openProject } from "./bench-project-api.ts";
import type { Artifacts, ZenroServer } from "./bench-server.ts";
import { seedReadmeRepo, withHomeServer } from "./bench-world.ts";

export type Typer = { send(text: string): Promise<void> };

export type TerminalWorld = {
  server: ZenroServer;
  open(): Promise<{ id: string; typer: Typer }>;
};

function appliedOf(reply: unknown): boolean {
  return typeof reply === "object" && reply !== null && Reflect.get(reply, "applied") === true;
}

/* numbered writes from one client */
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
    async ({ server, repo }) => {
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
