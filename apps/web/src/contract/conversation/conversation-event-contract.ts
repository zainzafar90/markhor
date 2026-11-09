import {
  CONTROL_KEYS,
  readControls,
  type AgentControls,
} from "../agent/agent-controls-contract.ts";
import { readOptionalAcpAgentId } from "../agent/acp-agent-contract.ts";
import { SUBAGENTS, type Subagents } from "./chat-settings-contract.ts";
import { readExact, readOptionalUuid, readUuid } from "../contract-reader.ts";
import { TITLE_SOURCES, type TitleSource } from "./conversation-contract.ts";
import { readConversationMarks, type ConversationMarks } from "./conversation-marks-contract.ts";
import { HARNESSES, type Harness } from "../agent/harness-contract.ts";

type ConversationCreated = {
  title: string;
  default_model: string;
  cwd: string;
  harness: Harness;
  project_id: string | null;
  subagents: Subagents;
  /* acp chats only */
  acp_agent?: string;
  /* a fork keeps its source turn's account */
  account_id?: string;
};

export type ConversationEventBody =
  | { type: "conversation.created"; data: ConversationCreated }
  | { type: "conversation.titled"; data: { title: string; source: TitleSource } }
  | {
      type: "conversation.settings_changed";
      data: AgentControls & { subagents: Subagents; default_model: string };
    }
  | { type: "conversation.marked"; data: ConversationMarks }
  /* a parked agent's own turn, its own block */
  | { type: "conversation.parked_reply"; data: { block_id: string; text: string } }
  /* a parked agent's tool call, one notice line */
  | { type: "conversation.parked_tool"; data: { block_id: string; text: string } };

export function readConversationEvent(
  type: ConversationEventBody["type"],
  value: unknown,
  path: string,
): ConversationEventBody {
  if (type === "conversation.titled") {
    const data = readExact(value, path, ["title", "source"]);

    return {
      type,
      data: { title: data.str("title"), source: data.oneOf("source", TITLE_SOURCES) },
    };
  }

  if (type === "conversation.parked_reply" || type === "conversation.parked_tool") {
    const data = readExact(value, path, ["block_id", "text"]);

    return { type, data: { block_id: data.str("block_id"), text: data.str("text") } };
  }

  if (type === "conversation.marked") {
    return { type, data: readConversationMarks(value, path) };
  }

  if (type === "conversation.settings_changed") {
    const data = readExact(value, path, ["subagents", "default_model", ...CONTROL_KEYS]);

    return {
      type,
      data: {
        subagents: data.oneOf("subagents", SUBAGENTS),
        default_model: data.str("default_model"),
        ...readControls(data),
      },
    };
  }

  /* project_id is absent before v8 */
  const data = readExact(
    value,
    path,
    ["title", "default_model", "cwd", "harness", "subagents"],
    ["project_id", "acp_agent", "account_id"],
  );

  return {
    type,
    data: {
      title: data.str("title"),
      default_model: data.str("default_model"),
      cwd: data.str("cwd"),
      harness: data.oneOf("harness", HARNESSES),
      project_id: readOptionalUuid(data, "project_id"),
      subagents: data.oneOf("subagents", SUBAGENTS),
      ...readOptionalAcpAgentId(data, "acp_agent"),
      ...(data.raw("account_id") === undefined ? {} : { account_id: readUuid(data, "account_id") }),
    },
  };
}
