import { PERMISSION_MODES, type PermissionMode } from "../agent/agent-controls-contract.ts";
import { AGENT_CLI_STATUSES, type AgentCliStatus } from "../agent/agent-cli-contract.ts";
import { fail, readExact, readTag, readUuid, readUuidItem } from "../contract-reader.ts";
import { HARNESSES, type Harness } from "../agent/harness-contract.ts";

const REFUSAL_REASONS = [
  "same_machine",
  "run_active",
  "already_moving",
  "agent_off",
  "agent_signed_out",
  "account_missing",
  "agent_too_old",
  "agent_missing",
  "attachments_too_big",
  "chat_too_long",
  "patch_too_big",
  "no_remote",
  "detached_head",
  "project_missing",
  "branch_not_on_remote",
  "branch_not_pushed",
  "remote_unreachable",
] as const;

export type RefusalReason = (typeof REFUSAL_REASONS)[number];

export type Refusal = { reason: RefusalReason; message: string };

export type MoveCounts = {
  blocks: number;
  turns: number;
  bookmarks: number;
  queued: number;
  attachments: number;
  attachment_bytes: number;
};

export type FolderPlan =
  | { state: "none" }
  | {
      state: "matched";
      project_name: string;
      branch: string;
      uncommitted_files: number;
      patch_bytes: number;
    }
  | { state: "missing"; remote_url: string };

type TargetAgent = {
  enabled: boolean;
  /* null: the agent has no managed CLI */
  status: AgentCliStatus | null;
};

/* ids are the target machine's own */
export type TargetAccount = { account_id: string; label: string };

export type TransferPreview = {
  environment_id: string;
  conversation_id: string;
  title: string;
  source_name: string;
  target_name: string;
  harness: Harness;
  model: string;
  permission_mode: PermissionMode;
  moves: MoveCounts;
  folder: FolderPlan;
  target_agent: TargetAgent;
  /* the target's accounts for this agent, besides Default */
  target_accounts: TargetAccount[];
  /* empty: the move may start */
  refusals: Refusal[];
};

function readCounts(value: unknown, path: string): MoveCounts {
  const counts = readExact(value, path, [
    "blocks",
    "turns",
    "bookmarks",
    "queued",
    "attachments",
    "attachment_bytes",
  ]);

  return {
    blocks: counts.uint("blocks"),
    turns: counts.uint("turns"),
    bookmarks: counts.uint("bookmarks"),
    queued: counts.uint("queued"),
    attachments: counts.uint("attachments"),
    attachment_bytes: counts.uint("attachment_bytes"),
  };
}

function readFolder(value: unknown, path: string): FolderPlan {
  const state = readTag(value, path, "state");

  if (state === "none") {
    readExact(value, path, ["state"]);

    return { state };
  }

  if (state === "matched") {
    const folder = readExact(value, path, [
      "state",
      "project_name",
      "branch",
      "uncommitted_files",
      "patch_bytes",
    ]);

    return {
      state,
      project_name: folder.str("project_name"),
      branch: folder.str("branch"),
      uncommitted_files: folder.uint("uncommitted_files"),
      patch_bytes: folder.uint("patch_bytes"),
    };
  }

  if (state === "missing") {
    return { state, remote_url: readExact(value, path, ["state", "remote_url"]).str("remote_url") };
  }

  return fail(`${path}.state`, "expected none, matched or missing");
}

function readRefusal(value: unknown, path: string): Refusal {
  const refusal = readExact(value, path, ["reason", "message"]);

  return { reason: refusal.oneOf("reason", REFUSAL_REASONS), message: refusal.str("message") };
}

function readTargetAccount(value: unknown, path: string): TargetAccount {
  const account = readExact(value, path, ["account_id", "label"]);

  return {
    account_id: readUuidItem(account.raw("account_id"), `${path}.account_id`),
    label: account.str("label"),
  };
}

function readTargetAgent(value: unknown, path: string): TargetAgent {
  const agent = readExact(value, path, ["enabled", "status"]);

  return {
    enabled: agent.bool("enabled"),
    status: agent.nullableOneOf("status", AGENT_CLI_STATUSES),
  };
}

export function readTransferPreview(value: unknown): TransferPreview {
  const preview = readExact(value, "transfer_preview", [
    "environment_id",
    "conversation_id",
    "title",
    "source_name",
    "target_name",
    "harness",
    "model",
    "permission_mode",
    "moves",
    "folder",
    "target_agent",
    "refusals",
  ]);

  return {
    environment_id: readUuid(preview, "environment_id"),
    conversation_id: readUuid(preview, "conversation_id"),
    title: preview.str("title"),
    source_name: preview.str("source_name"),
    target_name: preview.str("target_name"),
    harness: preview.oneOf("harness", HARNESSES),
    model: preview.str("model"),
    permission_mode: preview.oneOf("permission_mode", PERMISSION_MODES),
    moves: readCounts(preview.raw("moves"), "transfer_preview.moves"),
    folder: readFolder(preview.raw("folder"), "transfer_preview.folder"),
    target_agent: readTargetAgent(preview.raw("target_agent"), "transfer_preview.target_agent"),
    target_accounts:
      preview.raw("target_accounts") === undefined
        ? []
        : preview
            .list("target_accounts")
            .map((item, index) =>
              readTargetAccount(item, `transfer_preview.target_accounts[${index}]`),
            ),
    refusals: preview
      .list("refusals")
      .map((item, index) => readRefusal(item, `transfer_preview.refusals[${index}]`)),
  };
}
