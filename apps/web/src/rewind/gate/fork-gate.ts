import type { AcpAgent } from "../../contract/agent/acp-agent-contract.ts";

export const CANNOT_FORK = "This agent cannot fork a chat.";

export const CANNOT_REWIND = "This agent cannot rewind a chat.";

/* absent flags: older server, so offer it */
export function agentCanFork(acpAgent: AcpAgent | undefined): boolean {
  return acpAgent?.capabilities?.fork ?? true;
}
