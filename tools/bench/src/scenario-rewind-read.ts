import { call } from "./bench-api.ts";
import type { MarkhorServer } from "./bench-server.ts";

type Json = Record<string, unknown>;

export function field(value: unknown, key: string): unknown {
  return typeof value === "object" && value !== null && key in value
    ? (value as Json)[key]
    : undefined;
}

export async function runIdle(server: MarkhorServer, chat: string): Promise<boolean> {
  const page = await call(server, "GET", `/v1/conversations/${chat}/blocks`);

  return field(page, "active_run") === undefined;
}

/* user message ids, oldest first, read page by page like a client */
export async function userBlocks(server: MarkhorServer, chat: string): Promise<string[]> {
  const found: { ordinal: number; id: string }[] = [];
  let before: number | null = null;

  do {
    const query: string = before === null ? "" : `?before=${before}`;
    const page = await call(server, "GET", `/v1/conversations/${chat}/blocks${query}`);
    const blocks = field(page, "blocks");

    for (const block of Array.isArray(blocks) ? blocks : []) {
      if (field(block, "kind") === "user_text") {
        found.push({
          ordinal: Number(field(block, "ordinal")),
          id: String(field(block, "block_id")),
        });
      }
    }

    const next = field(page, "next_before");

    before = typeof next === "number" ? next : null;
  } while (before !== null);

  return found.toSorted((a, b) => a.ordinal - b.ordinal).map((block) => block.id);
}

export async function lastOrdinal(server: MarkhorServer, chat: string): Promise<number> {
  const turns = await call(server, "GET", `/v1/conversations/${chat}/turns?slots=400`);

  return Number(field(turns, "last_ordinal"));
}
