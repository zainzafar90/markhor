import type { OnboardingRecord } from "./onboarding-record.ts";
import type { StepId } from "./onboarding-steps.ts";

export type ChatFacts = {
  /* this page's server: the one that decides */
  current: "pending" | "failed" | "ready";
  /* every reachable server has answered or failed */
  settled: boolean;
  anyChats: boolean;
};

export type GateInput = { record: OnboardingRecord; chats: ChatFacts };

export type GateDecision =
  | { kind: "wait" }
  | { kind: "hidden" }
  | { kind: "show"; step: StepId }
  | { kind: "finish-silently" };

export function chatFacts(
  current: { kind: ChatFacts["current"] },
  settled: boolean,
  envs: readonly { chats: readonly unknown[] | null }[],
): ChatFacts {
  return {
    current: current.kind,
    settled,
    anyChats: envs.some((env) => env.chats !== null && env.chats.length > 0),
  };
}

/* setup shows only on chat-less servers or rerun */
export function gateDecision(input: GateInput): GateDecision {
  const { record, chats } = input;

  if (record.kind === "running" && record.rerun === true) {
    return { kind: "show", step: record.step };
  }

  if (record.kind !== "none" && record.kind !== "running") {
    return { kind: "hidden" };
  }

  const step = record.kind === "running" ? record.step : "welcome";

  if (chats.current !== "ready" || !chats.settled) {
    return record.kind === "running" ? { kind: "show", step } : { kind: "wait" };
  }

  return chats.anyChats ? { kind: "finish-silently" } : { kind: "show", step };
}
