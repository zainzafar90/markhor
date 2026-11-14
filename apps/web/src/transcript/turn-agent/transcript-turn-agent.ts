import type { Block } from "../../contract/run/block-contract.ts";
import type { AgentIdentity } from "../../handoff/handoff-agent-key.ts";

export type TurnAgent = Pick<AgentIdentity, "harness" | "acp_agent"> & { model?: string };

/* run.started agent, else last switch before */
export function turnAgent(
  order: readonly string[],
  get: (blockId: string) => Block | undefined,
  blockId: string,
): TurnAgent | null {
  const own = get(blockId);

  if (own?.kind === "user_text" && own.ran_by !== undefined) {
    return own.ran_by;
  }

  let found: TurnAgent | null = null;

  for (const id of order) {
    if (id === blockId) {
      return found;
    }

    const block = get(id);

    if (block?.kind === "agent_switch" && block.rewound === undefined) {
      found = {
        harness: block.agent,
        model: block.model,
        ...(block.acp_agent === undefined ? {} : { acp_agent: block.acp_agent }),
      };
    }
  }

  return null;
}
