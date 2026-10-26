import { MAX_GROUP_TARGETS } from "../contract/chat-group-request-contract.ts";
import type { FanOutTarget } from "./fan-out-target.ts";

export type FanOutPlan = { on: false } | { on: true; others: FanOutTarget[] };

export type FanOutAction =
  | { kind: "start"; target: FanOutTarget }
  | { kind: "add"; target: FanOutTarget }
  | { kind: "change"; index: number; patch: Partial<FanOutTarget> }
  | { kind: "remove"; index: number }
  | { kind: "stop" };

export const OFF: FanOutPlan = { on: false };

const MAX_OTHERS = MAX_GROUP_TARGETS - 1;

function added(plan: FanOutPlan, target: FanOutTarget): FanOutPlan {
  const others = plan.on ? plan.others : [];

  return others.length >= MAX_OTHERS ? plan : { on: true, others: [...others, target] };
}

function removed(plan: FanOutPlan, index: number): FanOutPlan {
  if (!plan.on) {
    return plan;
  }

  const others = plan.others.filter((_, at) => at !== index);

  return others.length === 0 ? OFF : { on: true, others };
}

export function planReducer(plan: FanOutPlan, action: FanOutAction): FanOutPlan {
  switch (action.kind) {
    case "start": {
      return plan.on ? plan : added(plan, action.target);
    }
    case "add": {
      return added(plan, action.target);
    }
    case "change": {
      return plan.on
        ? {
            on: true,
            others: plan.others.map((each, at) =>
              at === action.index ? { ...each, ...action.patch } : each,
            ),
          }
        : plan;
    }
    case "remove": {
      return removed(plan, action.index);
    }
    case "stop": {
      return OFF;
    }
  }
}
