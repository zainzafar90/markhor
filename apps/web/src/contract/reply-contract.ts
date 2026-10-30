import { readAcpAgents, type AcpAgent } from "./acp-agent-contract.ts";
import {
  COMMAND_STATUSES,
  readReceipt,
  type CommandStatus,
  type Receipt,
} from "./command-contract.ts";
import {
  fail,
  readExact,
  readNullableUuid,
  readOptionalStr,
  readTag,
  readUuid,
} from "./contract-reader.ts";
import { readHarness, type Harness } from "./harness-contract.ts";

export const ERROR_CODES = [
  "invalid",
  "unauthorized",
  "not_found",
  "command_id_conflict",
  "conversation_id_conflict",
  "group_id_conflict",
  "environment_mismatch",
  "run_mismatch",
  "approval_resolved",
  "question_answered",
  "unsupported",
  "rate_limited",
  "persistence_failed",
  "path_outside_home",
  "path_not_found",
  "path_exists",
  "not_a_git_repo",
  "project_id_conflict",
  "project_exists",
  "project_not_empty",
  "run_active",
  "no_changes",
  "push_rejected",
  "gh_missing",
  "gh_logged_out",
  "git_failed",
  "git_timeout",
  "git_auth_failed",
  "hook_failed",
  "git_identity_missing",
  "detached_head",
  "behind_upstream",
  "confirm_required",
  "git_busy",
  "settings_conflict",
  "checkpoint_unavailable",
  "rewind_stale",
  "pr_not_found",
  "pr_head_moved",
  "gh_rate_limited",
  "gh_timeout",
  "file_conflict",
  "terminal_off",
  "terminal_limit",
  "preview_off",
  "preview_limit",
  "peer_unreachable",
  "peer_rejected",
  "peer_no_reply",
  "switch_running",
  "switch_stale",
  "handoff_too_long",
  "account_in_use",
  "account_exists",
  "chat_moving",
  "move_refused",
  "transfer_id_conflict",
  "hub_only",
  "owner_only",
  "last_owner",
] as const;

export type ErrorCode = (typeof ERROR_CODES)[number];

export type AcceptedReply = {
  environment_id: string;
  replayed: boolean;
  receipt: Receipt;
  status: CommandStatus;
};

export type ErrorReply = {
  environment_id: string | null;
  error: ErrorCode;
  message: string;
  /* redacted tail of hook or git output */
  detail?: string;
  /* gh_rate_limited only */
  reset_at?: string;
};

export type OkReply = { environment_id: string };

export type EnvironmentInfo = {
  environment_id: string;
  journal_generation: number;
  seq: number;
  harnesses: Harness[];
  /* harnesses whose agent can steer a live turn */
  steer_harnesses: Harness[];
  /* configured ACP agents; empty when there are none */
  acp_agents: AcpAgent[];
  /* the machine's display name; absent from older servers */
  machine_name?: string;
};

export const RESOLVE_ACTIONS = ["cancel", "mark_done"] as const;

export type ResolveAction = (typeof RESOLVE_ACTIONS)[number];

export type ResolveCommand = { action: ResolveAction };

export function readAcceptedReply(value: unknown): AcceptedReply {
  const reply = readExact(value, "accepted", ["environment_id", "replayed", "receipt", "status"]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    replayed: reply.bool("replayed"),
    receipt: readReceipt(reply.raw("receipt"), "accepted.receipt"),
    status: reply.oneOf("status", COMMAND_STATUSES),
  };
}

export function readErrorReply(value: unknown): ErrorReply {
  const reply = readExact(
    value,
    "error",
    ["environment_id", "error", "message"],
    ["detail", "reset_at"],
  );

  return {
    environment_id: readNullableUuid(reply, "environment_id"),
    error: reply.oneOf("error", ERROR_CODES),
    message: reply.str("message"),
    ...(reply.raw("detail") === undefined ? {} : { detail: reply.str("detail") }),
    ...(reply.raw("reset_at") === undefined ? {} : { reset_at: reply.str("reset_at") }),
  };
}

export type AbandonReply = { outcome: "abandoned" } | { outcome: "exists"; status: CommandStatus };

export type SendAgainReply = { command_id: string; environment_id: string };

export function readAbandonReply(value: unknown): AbandonReply {
  switch (readTag(value, "abandon", "outcome")) {
    case "abandoned": {
      readExact(value, "abandon", ["outcome"]);

      return { outcome: "abandoned" };
    }
    case "exists": {
      const reply = readExact(value, "abandon", ["outcome", "status"]);

      return { outcome: "exists", status: reply.oneOf("status", COMMAND_STATUSES) };
    }
    default: {
      return fail("abandon.outcome", "unknown outcome");
    }
  }
}

export function readSendAgainReply(value: unknown): SendAgainReply {
  const reply = readExact(value, "send_again", ["command_id", "environment_id"]);

  return {
    command_id: readUuid(reply, "command_id"),
    environment_id: readUuid(reply, "environment_id"),
  };
}

export function readOkReply(value: unknown): OkReply {
  return { environment_id: readUuid(readExact(value, "ok", ["environment_id"]), "environment_id") };
}

/* the first harness is the default */
function readHarnesses(items: unknown[]): Harness[] {
  if (items.length === 0) {
    return fail("environment.harnesses", "expected at least one harness");
  }

  return items.map((item, index) => readHarness(item, `environment.harnesses[${index}]`));
}

export function readEnvironmentInfo(value: unknown): EnvironmentInfo {
  const info = readExact(
    value,
    "environment",
    ["environment_id", "journal_generation", "seq", "harnesses"],
    ["steer_harnesses", "acp_agents", "machine_name"],
  );
  const machine = readOptionalStr(info, "machine_name");
  const steer = info.raw("steer_harnesses") === undefined ? [] : info.list("steer_harnesses");
  const acp = info.raw("acp_agents") === undefined ? [] : info.list("acp_agents");

  return {
    environment_id: readUuid(info, "environment_id"),
    journal_generation: info.uint("journal_generation"),
    seq: info.uint("seq"),
    harnesses: readHarnesses(info.list("harnesses")),
    steer_harnesses: steer.map((item, index) =>
      readHarness(item, `environment.steer_harnesses[${index}]`),
    ),
    acp_agents: readAcpAgents(acp, "environment.acp_agents"),
    ...(machine === null ? {} : { machine_name: machine }),
  };
}

export function readResolveCommand(value: unknown): ResolveCommand {
  return { action: readExact(value, "resolve", ["action"]).oneOf("action", RESOLVE_ACTIONS) };
}
