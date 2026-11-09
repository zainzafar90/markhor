import { readCreateConversation } from "../conversation/conversation-contract.ts";
import { readConversationCreatedReply } from "../conversation/conversation-created-contract.ts";
import { readEnvironmentInfo } from "../workspace/environment-info-contract.ts";

export const ACP_READERS: Record<string, (value: unknown) => unknown> = {
  "conversation-create-acp.json": readCreateConversation,
  "conversation-created-reply-acp.json": readConversationCreatedReply,
  "environment-acp.json": readEnvironmentInfo,
};

export const ACP_OPTIONAL: Record<string, readonly string[]> = {
  "conversation-create-acp.json": ["harness", "acp_agent", "project_id", "mode", "subagents"],
  "conversation-created-reply-acp.json": ["acp_agent"],
  "environment-acp.json": [
    "steer_harnesses",
    "reference_harnesses",
    "acp_agents",
    "capabilities",
    "status",
    "version",
    "failure",
  ],
};
