import { readExact, readUuid, type Reader } from "../contract-reader.ts";
import { readOneOfOr } from "../contract-reader-fallback.ts";
import { RUN_END_STATUSES, type RunEndStatus } from "../run/run-end-contract.ts";

/* how the last run ended; reason is short */
type LastRunOutcome = { status: RunEndStatus; reason?: string };

/* what a needs-attention chat waits on */
export type PendingAsk =
  | { kind: "approval"; approval_id: string; summary: string }
  | { kind: "question"; question_id: string; summary: string }
  /* a newer server's ask */
  | { kind: "unknown"; summary: string };

const ASK_KINDS = ["approval", "question"] as const;

function present(summary: Reader, key: string): boolean {
  const value = summary.raw(key);

  return value !== undefined && value !== null;
}

/* both are absent on older servers */
export type SummaryOutcome = { last_run_outcome?: LastRunOutcome; pending_ask?: PendingAsk };

function readLastRunOutcomeField(
  summary: Reader,
  path: string,
): { last_run_outcome?: LastRunOutcome } {
  if (!present(summary, "last_run_outcome")) {
    return {};
  }

  const outcome = readExact(
    summary.raw("last_run_outcome"),
    `${path}.last_run_outcome`,
    ["status"],
    ["reason"],
  );

  return {
    last_run_outcome: {
      status: outcome.oneOf("status", RUN_END_STATUSES),
      ...(outcome.raw("reason") === undefined ? {} : { reason: outcome.str("reason") }),
    },
  };
}

function readPendingAskField(summary: Reader, path: string): { pending_ask?: PendingAsk } {
  if (!present(summary, "pending_ask")) {
    return {};
  }

  const ask = readExact(
    summary.raw("pending_ask"),
    `${path}.pending_ask`,
    ["kind", "summary"],
    ["approval_id", "question_id"],
  );
  const text = ask.str("summary");
  const kind = readOneOfOr(ask, "kind", ASK_KINDS, "unknown");

  if (kind === "unknown") {
    return { pending_ask: { kind, summary: text } };
  }

  if (kind === "approval") {
    return {
      pending_ask: { kind: "approval", approval_id: readUuid(ask, "approval_id"), summary: text },
    };
  }

  return {
    pending_ask: { kind: "question", question_id: readUuid(ask, "question_id"), summary: text },
  };
}

export function readSummaryOutcome(summary: Reader, path: string): SummaryOutcome {
  return { ...readLastRunOutcomeField(summary, path), ...readPendingAskField(summary, path) };
}
