import type { FlowKind } from "./use-onboarding-device.ts";

export type Step = "welcome" | "look" | "machines" | "agents" | "project" | "done";

/* a phone joins a set-up server; fewer steps */
export function stepsFor(kind: FlowKind): readonly Step[] {
  return kind === "desktop"
    ? ["welcome", "look", "machines", "agents", "project", "done"]
    : ["welcome", "look", "done"];
}

export function nextStep(steps: readonly Step[], step: Step): Step {
  return steps[steps.indexOf(step) + 1] ?? "done";
}

export function previousStep(steps: readonly Step[], step: Step): Step {
  return steps[steps.indexOf(step) - 1] ?? "welcome";
}
