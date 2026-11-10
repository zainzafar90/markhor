import type { AcpAgent } from "../../contract/agent/acp-agent-contract.ts";

export const CANNOT_SWITCH_LIVE =
  "This agent cannot change model mid-turn. Switch once it finishes.";

export function modelSwitchBlock(running: boolean, acpAgent: AcpAgent | undefined): string | null {
  return running && acpAgent?.capabilities?.model_in_place === false ? CANNOT_SWITCH_LIVE : null;
}
