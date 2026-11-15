import { readExact, readUuid } from "../contract-reader.ts";

/* the beta timer mode is not offered */
export const IDLE_COMPACTION_MODES = ["on_return", "never"] as const;

export type IdleCompactionMode = (typeof IDLE_COMPACTION_MODES)[number];

export type IdleCompactionReply = { environment_id: string; mode: IdleCompactionMode };

/* Claude cache lifetime; same as the server */
export const CLAUDE_CACHE_LIFETIME_MS = 70 * 60_000;

/* T3 floor; same as the server */
export const IDLE_COMPACT_MIN_TOKENS = 200_000;

export function readIdleCompactionSetting(value: unknown): { mode: IdleCompactionMode } {
  const setting = readExact(value, "idle_compaction", ["mode"]);

  return { mode: setting.oneOf("mode", IDLE_COMPACTION_MODES) };
}

export function readIdleCompactionReply(value: unknown): IdleCompactionReply {
  const reply = readExact(value, "idle_compaction", ["environment_id", "mode"]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    mode: reply.oneOf("mode", IDLE_COMPACTION_MODES),
  };
}
