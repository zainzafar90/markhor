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
  | { kind: "offer-resume"; step: StepId }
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

/* a known chat ends automatic setup, whatever the queries say */
export function gateDecision(input: GateInput): GateDecision {
  const { record, chats } = input;

  if (record.kind === "running" && record.rerun === true) {
    return { kind: "show", step: record.step };
  }

  if (record.kind !== "none" && record.kind !== "running") {
    return { kind: "hidden" };
  }

  if (chats.anyChats) {
    return record.kind === "running" && record.auto !== true
      ? { kind: "offer-resume", step: record.step }
      : { kind: "finish-silently" };
  }

  const step = record.kind === "running" ? record.step : "welcome";

  if (chats.current === "pending" || (record.kind === "none" && !chats.settled)) {
    return { kind: "wait" };
  }

  /* unknown chats must not block the app */
  if (chats.current === "failed" || !chats.settled) {
    return record.kind === "running" ? { kind: "offer-resume", step } : { kind: "wait" };
  }

  return { kind: "show", step };
}
