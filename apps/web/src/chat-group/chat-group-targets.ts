import { MAX_GROUP_TARGETS } from "../contract/conversation/chat-group-request-contract.ts";
import type { ChatGroupTarget } from "./chat-group-target.ts";

export type ChatGroupPlan = { on: false } | { on: true; others: ChatGroupTarget[] };

export type ChatGroupAction =
  | { kind: "start"; target: ChatGroupTarget }
  | { kind: "add"; target: ChatGroupTarget }
  | { kind: "change"; index: number; patch: Partial<ChatGroupTarget> }
  | { kind: "remove"; index: number }
  | { kind: "stop" };

export const OFF: ChatGroupPlan = { on: false };

const MAX_OTHERS = MAX_GROUP_TARGETS - 1;

function added(plan: ChatGroupPlan, target: ChatGroupTarget): ChatGroupPlan {
  const others = plan.on ? plan.others : [];

  return others.length >= MAX_OTHERS ? plan : { on: true, others: [...others, target] };
}

function removed(plan: ChatGroupPlan, index: number): ChatGroupPlan {
  if (!plan.on) {
    return plan;
  }

  const others = plan.others.filter((_, at) => at !== index);

  return others.length === 0 ? OFF : { on: true, others };
}

export function planReducer(plan: ChatGroupPlan, action: ChatGroupAction): ChatGroupPlan {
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
