import type { AgentRef, SwitchAgentRequest } from "../contract/transfer/handoff-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import type { MenuItem } from "../ui/menu.tsx";

export type PickTarget = Pick<
  SwitchAgentRequest,
  "harness" | "acp_agent" | "account" | "model" | "fresh"
>;

export type AgentChoice = {
  harness: Harness;
  acp_agent?: string;
  /* absent: the Default account */
  account?: string;
  label: string;
  models: readonly { id: string; label: string }[];
};

type Agent = { harness: Harness; acp_agent?: string; account?: string };

function agentKey(agent: Agent): string {
  const base =
    agent.acp_agent === undefined ? agent.harness : `${agent.harness}:${agent.acp_agent}`;

  return agent.account === undefined ? base : `${base}#${agent.account}`;
}

function sameAgent(left: Agent, right: Agent): boolean {
  return agentKey(left) === agentKey(right);
}

function targetOf(agent: Agent, model: string | null, fresh: boolean): PickTarget {
  return {
    harness: agent.harness,
    ...(agent.acp_agent === undefined ? {} : { acp_agent: agent.acp_agent }),
    ...(agent.account === undefined ? {} : { account: agent.account }),
    ...(model === null ? {} : { model }),
    fresh,
  };
}

export type SwitchInput = {
  current: AgentRef;
  pendingFrom: AgentRef | null;
  agents: readonly AgentChoice[];
  reason: string | null;
  modeBlock(agent: AgentChoice): string | null;
  pick(target: PickTarget): void;
};

function row(input: SwitchInput, item: MenuItem): MenuItem {
  return input.reason === null ? item : { ...item, disabled: true, hint: input.reason };
}

function currentRows(input: SwitchInput, agent: AgentChoice): MenuItem[] {
  return [
    row(input, {
      id: `agent:${agentKey(agent)}`,
      label: agent.label,
      checked: true,
      run: () => undefined,
    }),
    row(input, {
      id: "fresh",
      label: "Same agent, fresh session",
      run: () => input.pick(targetOf(agent, input.current.model, true)),
    }),
  ];
}

export function isUndoTarget(input: SwitchInput, agent: AgentChoice): boolean {
  return input.pendingFrom !== null && sameAgent(input.pendingFrom, agent);
}

function otherRows(input: SwitchInput, agent: AgentChoice): MenuItem[] {
  const key = agentKey(agent);
  const back = isUndoTarget(input, agent);
  const first: MenuItem = back
    ? {
        id: `agent:${key}`,
        label: agent.label,
        hint: "Undo the switch",
        checked: false,
        run: () => input.pick(targetOf(agent, input.pendingFrom?.model ?? null, false)),
      }
    : {
        id: `agent:${key}`,
        label: agent.label,
        checked: false,
        run: () => input.pick(targetOf(agent, null, false)),
      };
  const models = agent.models.map((model): MenuItem => ({
    id: `agent:${key}:${model.id}`,
    label: `${agent.label} · ${model.label}`,
    checked: false,
    run: () => input.pick(targetOf(agent, model.id, false)),
  }));
  const fallback: MenuItem = {
    id: `agent:${key}:default`,
    label: `${agent.label} · Default`,
    checked: false,
    run: () => input.pick(targetOf(agent, null, false)),
  };

  const blocked = input.modeBlock(agent);

  return [first, ...(back ? [fallback] : []), ...models].map((item) =>
    blocked === null ? row(input, item) : { ...item, disabled: true, hint: blocked },
  );
}

export function switchItems(input: SwitchInput): MenuItem[] {
  return input.agents.flatMap((agent) =>
    sameAgent(agent, input.current) ? currentRows(input, agent) : otherRows(input, agent),
  );
}
