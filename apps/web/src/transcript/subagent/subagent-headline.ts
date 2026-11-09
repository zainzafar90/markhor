import type { SubagentFacts } from "../../contract/subagent/subagent-facts-contract.ts";

const STATUS_WORDS = {
  running: "Working",
  completed: "Done",
  failed: "Failed",
  stopped: "Stopped",
} as const;

export function subagentHeadline(facts: SubagentFacts): string {
  const latest = facts.steps.at(-1);
  const status = STATUS_WORDS[facts.status];

  return latest === undefined ? status : `${status} · ${latest}`;
}
