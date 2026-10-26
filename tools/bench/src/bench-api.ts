import type { ZenroServer } from "./bench-server.ts";
import { waitUntil } from "./bench-stats.ts";

const REQUEST_TIMEOUT_MS = 15_000;

function hex(bytes: Uint8Array): string {
  return Array.from(bytes, (byte) => byte.toString(16).padStart(2, "0")).join("");
}

/* copy of apps/web/src/api/uuid-v7.ts */
export function uuidV7(now: number = Date.now()): string {
  const bytes = crypto.getRandomValues(new Uint8Array(16));
  let time = now;

  for (let index = 5; index >= 0; index -= 1) {
    bytes[index] = time % 256;
    time = Math.floor(time / 256);
  }

  bytes[6] = ((bytes[6] ?? 0) & 0x0f) | 0x70;
  bytes[8] = ((bytes[8] ?? 0) & 0x3f) | 0x80;

  const text = hex(bytes);

  return `${text.slice(0, 8)}-${text.slice(8, 12)}-${text.slice(12, 16)}-${text.slice(16, 20)}-${text.slice(20)}`;
}

type Body = Record<string, unknown> | Uint8Array<ArrayBuffer>;

function jsonOrBytes(body: Body | undefined): BodyInit | undefined {
  if (body === undefined || body instanceof Uint8Array) {
    return body;
  }

  return JSON.stringify(body);
}

/* bytes go raw, anything else as JSON */
export async function call(
  server: ZenroServer,
  method: string,
  path: string,
  body?: Body,
  timeoutMs: number = REQUEST_TIMEOUT_MS,
): Promise<unknown> {
  const auth = { Authorization: `Bearer ${server.token}` };
  const raw = body instanceof Uint8Array;
  const response = await fetch(`${server.origin}${path}`, {
    method,
    headers: raw ? auth : { ...auth, "Content-Type": "application/json" },
    body: jsonOrBytes(body),
    signal: AbortSignal.timeout(timeoutMs),
  });
  const text = await response.text();

  if (!response.ok) {
    throw new Error(`${method} ${path}: HTTP ${response.status}: ${text.slice(0, 300)}`);
  }

  const parsed: unknown = JSON.parse(text);

  return parsed;
}

/* cwd: the chat's folder; none makes a scratch one */
export async function createConversation(
  server: ZenroServer,
  title: string,
  cwd: string | null = null,
): Promise<string> {
  const id = uuidV7();

  await call(server, "POST", "/v1/conversations", {
    conversation_id: id,
    title,
    harness: "fake",
    cwd,
  });

  return id;
}

export async function openProject(server: ZenroServer, repo: string): Promise<string> {
  const project = uuidV7();

  await call(server, "POST", "/v1/projects/open", {
    project_id: project,
    path: repo,
    default_harness: "fake",
  });

  return project;
}

export async function openChat(server: ZenroServer, project: string): Promise<string> {
  const chat = uuidV7();

  await call(server, "POST", "/v1/conversations", {
    conversation_id: chat,
    project_id: project,
    mode: "in_folder",
  });

  return chat;
}

/* a chat in a project opened on repo */
export async function openRepoChat(server: ZenroServer, repo: string): Promise<string> {
  return openChat(server, await openProject(server, repo));
}

export async function sendText(
  server: ZenroServer,
  conversation: string,
  text: string,
  attachments: readonly string[] = [],
) {
  await call(server, "POST", `/v1/conversations/${conversation}/commands`, {
    command_id: uuidV7(),
    kind: "queue_next",
    text,
    settings: { model: null },
    ...(attachments.length > 0 && { attachments }),
  });
}

export async function steerRun(
  server: ZenroServer,
  conversation: string,
  runId: string,
  text: string,
) {
  await call(server, "POST", `/v1/conversations/${conversation}/commands`, {
    command_id: uuidV7(),
    kind: "steer",
    text,
    settings: { model: null },
    expected_run_id: runId,
  });
}

/* user rows carry no run id; agent rows do */
export async function liveRunId(server: ZenroServer, conversation: string): Promise<string | null> {
  const reply = await call(server, "GET", `/v1/conversations/${conversation}/blocks`);
  const blocks = typeof reply === "object" && reply !== null && "blocks" in reply;
  const list: unknown[] = blocks && Array.isArray(reply.blocks) ? reply.blocks : [];

  for (const block of list) {
    if (typeof block === "object" && block !== null && "run_id" in block) {
      if (typeof block.run_id === "string") {
        return block.run_id;
      }
    }
  }

  return null;
}

export async function journalHead(server: ZenroServer): Promise<number> {
  const reply = await call(server, "GET", "/v1/environment");

  if (typeof reply === "object" && reply !== null && "seq" in reply) {
    if (typeof reply.seq === "number") {
      return reply.seq;
    }
  }

  throw new Error(`/v1/environment has no numeric seq: ${JSON.stringify(reply)}`);
}

export async function conversationStatuses(server: ZenroServer): Promise<Map<string, string>> {
  const reply = await call(server, "GET", "/v1/conversations");
  const items = typeof reply === "object" && reply !== null && "conversations" in reply;
  const list: unknown[] = items && Array.isArray(reply.conversations) ? reply.conversations : [];
  const statuses = new Map<string, string>();

  for (const item of list) {
    if (typeof item === "object" && item !== null && "conversation_id" in item) {
      const status = "status" in item ? String(item.status) : "unknown";

      statuses.set(String(item.conversation_id), status);
    }
  }

  return statuses;
}

/* every chat in ids idle, else a timeout error */
export async function waitIdle(
  server: ZenroServer,
  ids: readonly string[],
  timeoutMs: number,
  what: string,
): Promise<void> {
  await waitUntil(
    async () => {
      const statuses = await conversationStatuses(server);

      return ids.every((id) => statuses.get(id) === "idle");
    },
    timeoutMs,
    what,
  );
}
