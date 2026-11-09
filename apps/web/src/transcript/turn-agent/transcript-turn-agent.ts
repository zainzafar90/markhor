import type { Block } from "../../contract/run/block-contract.ts";
import type { AgentIdentity } from "../../handoff/handoff-agent-key.ts";

type TurnAgent = Pick<AgentIdentity, "harness" | "acp_agent">;

/* null until a loaded switch precedes the turn */
export function turnAgent(
  order: readonly string[],
  get: (blockId: string) => Block | undefined,
  blockId: string,
): TurnAgent | null {
  let found: TurnAgent | null = null;

  for (const id of order) {
    if (id === blockId) {
      return found;
    }

    const block = get(id);

    if (block?.kind === "agent_switch" && block.rewound === undefined) {
      found = {
        harness: block.agent,
        ...(block.acp_agent === undefined ? {} : { acp_agent: block.acp_agent }),
      };
    }
  }

  return null;
}
