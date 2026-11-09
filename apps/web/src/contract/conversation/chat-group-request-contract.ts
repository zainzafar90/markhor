import { PERMISSION_MODES, type PermissionMode } from "../agent/agent-controls-contract.ts";
import { readOptionalFlag, readOptionalIds } from "../workspace/attachment-contract.ts";
import {
  readExact,
  readOptionalStr,
  readOptionalUuid,
  readUuid,
  type Reader,
} from "../contract-reader.ts";
import { readOptionalAcpAgentId } from "../agent/acp-agent-contract.ts";
import { HARNESSES, type Harness } from "../agent/harness-contract.ts";

export const MIN_GROUP_TARGETS = 2;

export const MAX_GROUP_TARGETS = 4;

export const GROUP_PLACEMENTS = ["worktree", "in_folder"] as const;

export type GroupPlacement = (typeof GROUP_PLACEMENTS)[number];

/* client-owned ids; a retry replays */
export type GroupTarget = {
  conversation_id: string;
  command_id: string;
  harness: Harness;
  /* acp only: which configured agent */
  acp_agent?: string;
  model: string | null;
  effort: string | null;
  /* null: the agent's own start mode, never raised */
  permission_mode: PermissionMode | null;
};

export type CreateChatGroup = {
  group_id: string;
  text: string;
  project_id: string | null;
  placement: GroupPlacement;
  targets: GroupTarget[];
  /* omitted when empty or false */
  attachments?: string[];
  images_as_files?: boolean;
  /* worktree placement: the base every target branches from */
  base?: string;
};

export type KeepGroupChat = { conversation_id: string };

const TARGET_KEYS = ["conversation_id", "command_id", "harness"];
const TARGET_OPTIONAL = ["acp_agent", "model", "effort", "permission_mode"];

function readTarget(value: unknown, path: string): GroupTarget {
  const target = readExact(value, path, TARGET_KEYS, TARGET_OPTIONAL);

  return {
    conversation_id: readUuid(target, "conversation_id"),
    command_id: readUuid(target, "command_id"),
    harness: target.oneOf("harness", HARNESSES),
    ...readOptionalAcpAgentId(target, "acp_agent"),
    model: readOptionalStr(target, "model"),
    effort: readOptionalStr(target, "effort"),
    permission_mode: target.nullableOneOf("permission_mode", PERMISSION_MODES),
  };
}

function readTargets(body: Reader): GroupTarget[] {
  return body
    .list("targets")
    .map((item, index) => readTarget(item, `${body.path}.targets[${index}]`));
}

export function readCreateChatGroup(value: unknown): CreateChatGroup {
  const body = readExact(
    value,
    "chat_group_create",
    ["group_id", "text", "placement", "targets"],
    ["project_id", "attachments", "images_as_files", "base"],
  );
  const base = readOptionalStr(body, "base");
  const attachments = readOptionalIds(body, "attachments");
  const imagesAsFiles = readOptionalFlag(body, "images_as_files");

  return {
    group_id: readUuid(body, "group_id"),
    text: body.str("text"),
    project_id: readOptionalUuid(body, "project_id"),
    placement: body.oneOf("placement", GROUP_PLACEMENTS),
    targets: readTargets(body),
    ...(attachments.length > 0 && { attachments }),
    ...(imagesAsFiles && { images_as_files: true }),
    ...(base !== null && { base }),
  };
}

export function readKeepGroupChat(value: unknown): KeepGroupChat {
  const body = readExact(value, "chat_group_keep", ["conversation_id"]);

  return { conversation_id: readUuid(body, "conversation_id") };
}
