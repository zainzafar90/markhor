import { readAgentCliList, readAgentUpdateReply } from "./agent-cli-contract.ts";

export const AGENT_CLI_READERS: Record<string, (value: unknown) => unknown> = {
  "reply-agent-cli-list.json": readAgentCliList,
  "reply-agent-update.json": readAgentUpdateReply,
};
