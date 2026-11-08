import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import type { AgentRef } from "../contract/transfer/handoff-contract.ts";

/* account absent: default */
export type AgentIdentity = Pick<AgentRef, "harness" | "acp_agent" | "account">;

export function agentKey(agent: AgentIdentity): string {
  const base =
    agent.acp_agent === undefined ? agent.harness : `${agent.harness}:${agent.acp_agent}`;

  return agent.account === undefined ? base : `${base}#${agent.account}`;
}

export function sameAgent(left: AgentIdentity, right: AgentIdentity): boolean {
  return agentKey(left) === agentKey(right);
}

export function agentOfSummary(summary: ConversationSummary): AgentRef {
  return {
    harness: summary.harness,
    ...(summary.acp_agent === undefined ? {} : { acp_agent: summary.acp_agent }),
    model: summary.default_model,
    ...(summary.account_id === undefined ? {} : { account: summary.account_id }),
  };
}
