import type { Block } from "../contract/run/block-contract.ts";
import type { TimelineTurns } from "../contract/conversation/timeline-contract.ts";

export function loadedTimeline(
  blocks: readonly Block[],
  slots: number,
  environmentId: string,
): TimelineTurns {
  const prompts = blocks
    .filter((block) => block.kind === "user_text" && block.rewound === undefined)
    .toSorted((a, b) => a.ordinal - b.ordinal);
  const groups: TimelineTurns["groups"] = [];
  const size = slots > 0 ? Math.max(1, Math.ceil(prompts.length / slots)) : 0;

  if (size > 0) {
    for (let at = 0; at < prompts.length; at += size) {
      const prompt = prompts[at];

      if (prompt !== undefined) {
        groups.push({ ordinal: prompt.ordinal, turns: Math.min(size, prompts.length - at) });
      }
    }
  }

  return {
    environment_id: environmentId,
    turns: prompts.length,
    last_ordinal: prompts.at(-1)?.ordinal ?? 0,
    groups,
  };
}
