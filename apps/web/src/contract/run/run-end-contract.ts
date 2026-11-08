import { readExact, type Reader } from "../contract-reader.ts";

export const RUN_END_STATUSES = ["completed", "failed", "interrupted"] as const;

export type RunEndStatus = (typeof RUN_END_STATUSES)[number];

/* absent when the reason is unknown */
export const END_REASONS = [
  "rate_limit",
  "usage_limit",
  "overloaded",
  "signed_out",
  "context_full",
  "aborted",
] as const;

export type EndReason = (typeof END_REASONS)[number];

const NOTICE_KINDS = [
  "context_lost",
  "retrying",
  "stalled",
  "compaction_failed",
  "approval_refused",
] as const;

type NoticeKind = (typeof NOTICE_KINDS)[number];

export type RunEnded = { status: RunEndStatus; error: string | null; reason?: EndReason };

export type RunEndEventBody =
  | { type: "run.ended"; data: RunEnded }
  | { type: "run.notice"; data: { block_id: string; kind: NoticeKind; text: string } };

/* the server omits a missing reason */
export function readRunEnded(reader: Reader): RunEnded {
  const reason = reader.nullableOneOf("reason", END_REASONS);
  const ended = {
    status: reader.oneOf("status", RUN_END_STATUSES),
    error: reader.nullableStr("error"),
  };

  return reason === null ? ended : { ...ended, reason };
}

export function readRunEndEvent(
  type: RunEndEventBody["type"],
  value: unknown,
  path: string,
): RunEndEventBody {
  if (type === "run.ended") {
    return { type, data: readRunEnded(readExact(value, path, ["status", "error"], ["reason"])) };
  }

  const data = readExact(value, path, ["block_id", "kind", "text"]);

  return {
    type,
    data: {
      block_id: data.str("block_id"),
      kind: data.oneOf("kind", NOTICE_KINDS),
      text: data.str("text"),
    },
  };
}
