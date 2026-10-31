import type { FlowKind } from "./use-onboarding-device.ts";

export type Step = "welcome" | "look" | "agents" | "project" | "done";

/* a phone joins a set-up server, so it has less to do */
export function stepsFor(kind: FlowKind): readonly Step[] {
  return kind === "desktop"
    ? ["welcome", "look", "agents", "project", "done"]
    : ["welcome", "look", "done"];
}

export function nextStep(steps: readonly Step[], step: Step): Step {
  return steps[steps.indexOf(step) + 1] ?? "done";
}

export function previousStep(steps: readonly Step[], step: Step): Step {
  return steps[steps.indexOf(step) - 1] ?? "welcome";
}

/* the welcome and the ending are not counted */
export function stepNumber(steps: readonly Step[], step: Step): { at: number; total: number } {
  return { at: steps.indexOf(step), total: steps.length - 2 };
}
