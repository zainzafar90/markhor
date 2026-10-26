import { readProjectAgentTools, readProjectAgentToolsReply } from "./agent-tools-contract.ts";

export const AGENT_TOOLS_READERS: Record<string, (value: unknown) => unknown> = {
  "project-agent-tools.json": readProjectAgentTools,
  "reply-project-agent-tools.json": readProjectAgentToolsReply,
};
