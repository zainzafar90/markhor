import {
  CONTROL_KEYS,
  PERMISSION_MODES,
  PLAN_MODES,
  readControls,
  type AgentControls,
  type PermissionMode,
  type PlanMode,
} from "../agent/agent-controls-contract.ts";
import { readExact, readOptionalStr, readUuid } from "../contract-reader.ts";

export const SUBAGENTS = ["on", "off"] as const;

export type Subagents = (typeof SUBAGENTS)[number];

/* null fields stay unchanged; all null is invalid */
export type ChatSettings = {
  subagents: Subagents | null;
  default_model: string | null;
  permission_mode: PermissionMode | null;
  plan: PlanMode | null;
  effort: string | null;
  /* a change from an older revision conflicts */
  expected_settings_revision: number | null;
};

/* null fields stay unchanged; all null is invalid */
export type AgentOptionsChange = {
  fast_mode: boolean | null;
  thinking: boolean | null;
  expected_settings_revision: number;
};

/* uncached_reread: the next turn misses the cache once */
export type ChatSettingsReply = AgentControls & {
  environment_id: string;
  replayed: boolean;
  conversation_id: string;
  subagents: Subagents;
  default_model: string;
  settings_revision: number;
  uncached_reread: boolean;
};

export function readChatSettings(value: unknown): ChatSettings {
  const settings = readExact(
    value,
    "settings",
    [],
    ["subagents", "default_model", ...CONTROL_KEYS, "expected_settings_revision"],
  );
  const expected = settings.raw("expected_settings_revision");

  return {
    subagents: settings.nullableOneOf("subagents", SUBAGENTS),
    default_model: readOptionalStr(settings, "default_model"),
    permission_mode: settings.nullableOneOf("permission_mode", PERMISSION_MODES),
    plan: settings.nullableOneOf("plan", PLAN_MODES),
    effort: readOptionalStr(settings, "effort"),
    expected_settings_revision:
      expected === undefined ? null : settings.nullableUint("expected_settings_revision"),
  };
}

export function readChatSettingsReply(value: unknown): ChatSettingsReply {
  const reply = readExact(value, "settings_reply", [
    "environment_id",
    "replayed",
    "conversation_id",
    "subagents",
    "default_model",
    ...CONTROL_KEYS,
    "settings_revision",
    "uncached_reread",
  ]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    replayed: reply.bool("replayed"),
    conversation_id: readUuid(reply, "conversation_id"),
    subagents: reply.oneOf("subagents", SUBAGENTS),
    default_model: reply.str("default_model"),
    ...readControls(reply),
    settings_revision: reply.uint("settings_revision"),
    uncached_reread: reply.bool("uncached_reread"),
  };
}
