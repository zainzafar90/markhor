import {
  MAX_GROUP_TARGETS,
  MIN_GROUP_TARGETS,
} from "../contract/conversation/chat-group-request-contract.ts";
import type { ChatGroupTarget } from "./chat-group-target.ts";

export type OpenSeat = "in" | "out";

export type ChatGroupPlan = { on: false } | { on: true; others: ChatGroupTarget[]; open: OpenSeat };

type ChatGroupAction =
  | { kind: "start"; target: ChatGroupTarget }
  | { kind: "add"; target: ChatGroupTarget }
  | { kind: "change"; index: number; patch: Partial<ChatGroupTarget> }
  | { kind: "replace"; index: number; target: ChatGroupTarget }
  | { kind: "remove"; index: number }
  | { kind: "leave-open" }
  | { kind: "join-open" }
  | { kind: "stop" };

export const OFF: ChatGroupPlan = { on: false };

function seatOf(plan: ChatGroupPlan): OpenSeat {
  return plan.on ? plan.open : "in";
}

function room(open: OpenSeat): number {
  return open === "in" ? MAX_GROUP_TARGETS - 1 : MAX_GROUP_TARGETS;
}

function added(plan: ChatGroupPlan, target: ChatGroupTarget): ChatGroupPlan {
  const others = plan.on ? plan.others : [];
  const open = seatOf(plan);

  return others.length >= room(open) ? plan : { on: true, others: [...others, target], open };
}

function removed(plan: ChatGroupPlan, index: number): ChatGroupPlan {
  if (!plan.on) {
    return plan;
  }

  const others = plan.others.filter((_, at) => at !== index);

  if (others.length === 0) {
    return OFF;
  }

  /* a group of one is never sent */
  const open = others.length < MIN_GROUP_TARGETS ? "in" : plan.open;

  return { on: true, others, open };
}

function seated(plan: ChatGroupPlan, open: OpenSeat): ChatGroupPlan {
  if (!plan.on) {
    return plan;
  }

  return open === "out" && plan.others.length < MIN_GROUP_TARGETS ? plan : { ...plan, open };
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
            open: plan.open,
          }
        : plan;
    }
    case "replace": {
      return plan.on
        ? {
            on: true,
            others: plan.others.map((each, at) => (at === action.index ? action.target : each)),
            open: plan.open,
          }
        : plan;
    }
    case "leave-open": {
      return seated(plan, "out");
    }
    case "join-open": {
      return seated(plan, "in");
    }
    case "remove": {
      return removed(plan, action.index);
    }
    case "stop": {
      return OFF;
    }
  }
}
