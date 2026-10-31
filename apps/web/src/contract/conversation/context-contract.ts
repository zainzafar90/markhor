import { readExact, type Reader } from "../contract-reader.ts";

/* the agent's own compaction, queued like a message */
export const COMPACT_COMMAND = "/compact";

/* window null: the agent did not say */
export type ContextFill = { used_tokens: number; window_tokens: number | null };

/* null: the agent did not report it */
export type CompactionCounts = { before_tokens: number | null; after_tokens: number | null };

export type CompactionBlockBody = { kind: "compaction" } & CompactionCounts;

export const COMPACTION_KEYS = ["before_tokens", "after_tokens"] as const;

export type ContextEventBody =
  | { type: "run.context"; data: ContextFill }
  | { type: "run.compacted"; data: { block_id: string } & CompactionCounts };

export function readContextFill(value: unknown, path: string): ContextFill {
  const fill = readExact(value, path, ["used_tokens", "window_tokens"]);

  return {
    used_tokens: fill.uint("used_tokens"),
    window_tokens: fill.nullableUint("window_tokens"),
  };
}

function readCounts(reader: Reader): CompactionCounts {
  return {
    before_tokens: reader.nullableUint("before_tokens"),
    after_tokens: reader.nullableUint("after_tokens"),
  };
}

export function readCompactionBlockBody(block: Reader): CompactionBlockBody {
  return { kind: "compaction", ...readCounts(block) };
}

export function readContextEvent(
  type: ContextEventBody["type"],
  value: unknown,
  path: string,
): ContextEventBody {
  if (type === "run.context") {
    return { type, data: readContextFill(value, path) };
  }

  const data = readExact(value, path, ["block_id", ...COMPACTION_KEYS]);

  return { type, data: { block_id: data.str("block_id"), ...readCounts(data) } };
}
