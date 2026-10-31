import type { Harness } from "../contract/agent/harness-contract.ts";
import type { AgentLimits } from "../contract/agent/usage-limits-contract.ts";
import { relativeTime } from "../conversations/relative-time.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import { agentLimitsView, type LimitLevel, type ResetState } from "./usage-limit-model.ts";

export type IslandLimit = {
  key: string;
  harness: Harness;
  label: string;
  percent: number;
  level: LimitLevel;
  reset: ResetState;
};

export type IslandView = {
  /* the most used 5-hour window */
  primary: IslandLimit;
  others: IslandLimit[];
  /* newest reading, iso */
  observedAt: string;
};

function limitsOf(agent: AgentLimits, now: number): { limits: IslandLimit[]; observedAt: string } {
  const view = agentLimitsView(agent, now);

  if (view.kind !== "observed") {
    return { limits: [], observedAt: "" };
  }

  const limits = view.windows.flatMap((window): IslandLimit[] =>
    window.percent === null
      ? []
      : [
          {
            key: `${view.harness}:${window.id}`,
            harness: view.harness,
            label: `${HARNESS_LABEL[view.harness]} ${window.label.toLowerCase()}`,
            percent: window.percent,
            level: window.level,
            reset: window.reset,
          },
        ],
  );

  return { limits, observedAt: view.observedAt };
}

/* null: no agent has a reading, so the island is not shown */
export function islandView(agents: readonly AgentLimits[], now: number): IslandView | null {
  const read = agents.map((agent) => limitsOf(agent, now));
  const firsts = read.flatMap((each) => each.limits.slice(0, 1));
  const primary = firsts.toSorted((left, right) => right.percent - left.percent)[0];

  if (primary === undefined) {
    return null;
  }

  const observedAt =
    read
      .map((each) => each.observedAt)
      .toSorted()
      .at(-1) ?? "";

  return {
    primary,
    others: read.flatMap((each) => each.limits).filter((limit) => limit.key !== primary.key),
    observedAt,
  };
}

/* "2h 12m", "reset" once passed, "—" when unknown */
export function resetShort(reset: ResetState): string {
  if (reset.kind === "ahead") {
    return reset.text;
  }

  return reset.kind === "passed" ? "reset" : "—";
}

export function updatedText(observedAt: string, now: number): string {
  const ago = relativeTime(observedAt, now);

  if (ago === null) {
    return "Updated recently";
  }

  return ago === "now" ? "Updated just now" : `Updated ${ago} ago`;
}
