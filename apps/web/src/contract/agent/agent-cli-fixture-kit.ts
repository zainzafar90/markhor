import { readAgentCliList, readAgentUpdateReply } from "./agent-cli-contract.ts";
import { readAntigravity, readAntigravityCallback } from "./antigravity-contract.ts";

export const AGENT_CLI_READERS: Record<string, (value: unknown) => unknown> = {
  "reply-agent-cli-list.json": readAgentCliList,
  "reply-agent-update.json": readAgentUpdateReply,
  "reply-antigravity.json": readAntigravity,
  "reply-antigravity-ready.json": readAntigravity,
  "reply-antigravity-signing-in.json": readAntigravity,
  "request-antigravity-callback.json": readAntigravityCallback,
};
