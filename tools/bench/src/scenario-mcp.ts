import { DatabaseSync } from "node:sqlite";
import { join } from "node:path";

import { call, uuidV7 } from "./bench-api.ts";
import type { Artifacts } from "./bench-server.ts";
import { repeat, sleep, timed } from "./bench-stats.ts";
import { serverCpuMs } from "./bench-terminal-cpu.ts";
import { callOk } from "./scenario-mcp-client.ts";
import { withMcpWorld, type McpWorld } from "./scenario-mcp-world.ts";

const CHATS = 500;
const LIST_SAMPLES = 40;
const WARMUP_CALLS = 5;
/* one parent may start 6 chats a minute; so 6 parents of 6 */
const PARENTS = 6;
const CREATES_PER_PARENT = 6;

export type McpResult = {
  chats: number;
  listMs: number[];
  createMs: number[];
  waitCpuMs: number;
  waitSeconds: number;
  listed: number;
};

function listedCount(reply: unknown): number {
  if (typeof reply === "object" && reply !== null && "chats" in reply) {
    return Array.isArray(reply.chats) ? reply.chats.length : 0;
  }

  throw new Error(`list_chats has no chats: ${JSON.stringify(reply)}`);
}

/* the edge allows 120 writes a minute, so copy one real chat row */
function cloneChats(dataDir: string, template: string): void {
  const db = new DatabaseSync(join(dataDir, "markhor.sqlite3"));
  const columns = db
    .prepare("SELECT name FROM pragma_table_info('conversations')")
    .all()
    .map((row) => String(row.name));
  const fresh = new Set(["conversation_id", "native_session_id"]);
  const names = columns.join(", ");
  const values = columns.map((name) => (fresh.has(name) ? "?" : name)).join(", ");
  const insert = db.prepare(
    `INSERT INTO conversations (${names}) SELECT ${values} FROM conversations WHERE conversation_id = ?`,
  );

  db.exec("BEGIN");

  for (let index = 1; index < CHATS; index += 1) {
    insert.run(uuidV7(), crypto.randomUUID(), template);
  }

  db.exec("COMMIT");
  db.close();
}

async function addChats(world: McpWorld): Promise<void> {
  const template = uuidV7();

  await call(world.server, "POST", "/v1/conversations", {
    conversation_id: template,
    project_id: world.project,
    mode: "in_folder",
  });
  cloneChats(world.dataDir, template);
}

function chatIdOf(made: unknown): string {
  const chat = typeof made === "object" && made !== null && "chat_id" in made ? made.chat_id : null;

  if (typeof chat !== "string") {
    throw new Error(`create_chat returned no chat id: ${JSON.stringify(made)}`);
  }

  return chat;
}

/* each child ends before the next create, so the live cap never bites */
async function createTimes(world: McpWorld): Promise<number[]> {
  const samples: number[] = [];

  for (let parent = 0; parent < PARENTS; parent += 1) {
    const { handle } = await world.lead("[fake:hang] lead");

    for (let index = 0; index < CREATES_PER_PARENT; index += 1) {
      let made: unknown = null;

      samples.push(
        await timed(async () => {
          made = await callOk(handle, "create_chat", {
            key: `bench-${index}`,
            agent: "fake",
            prompt: "Summarise the repo",
            folder: "same_folder",
          });
        }),
      );
      await callOk(handle, "wait_for_turn", { chat_id: chatIdOf(made), timeout_seconds: 30 });
    }
  }

  return samples;
}

/* cpu the server spends while one call waits on a child that never ends */
async function waitCpu(world: McpWorld, seconds: number): Promise<number> {
  const { handle } = await world.lead("[fake:hang] waiter");
  const made = await callOk(handle, "create_chat", {
    key: "held",
    agent: "fake",
    prompt: "[fake:hang] hold",
    folder: "same_folder",
  });
  const chat = chatIdOf(made);

  await sleep(500);

  const before = await serverCpuMs(world.server.pid);

  await callOk(handle, "wait_for_turn", { chat_id: chat, timeout_seconds: seconds });

  return (await serverCpuMs(world.server.pid)) - before;
}

export function runMcp(artifacts: Artifacts, waitSeconds: number): Promise<McpResult> {
  return withMcpWorld(artifacts, async (world) => {
    await addChats(world);

    const { handle } = await world.lead("[fake:hang] lead");

    await repeat(WARMUP_CALLS, () => callOk(handle, "list_chats", {}));

    const listed = listedCount(await callOk(handle, "list_chats", {}));
    const listMs = await repeat(LIST_SAMPLES, () => timed(() => callOk(handle, "list_chats", {})));
    const createMs = await createTimes(world);
    const waitCpuMs = await waitCpu(world, waitSeconds);

    return { chats: CHATS, listMs, createMs, waitCpuMs, waitSeconds, listed };
  });
}
