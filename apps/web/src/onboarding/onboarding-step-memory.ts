import type { Step } from "./onboarding-steps.ts";

const KEY = "markhor.onboarding.step";
const STEPS: readonly Step[] = ["welcome", "look", "machines", "agents", "project", "done"];

export function parseStep(text: string | null): Step {
  return STEPS.find((step) => step === text) ?? "welcome";
}

export function readStep(): Step {
  try {
    return parseStep(window.sessionStorage.getItem(KEY));
  } catch {
    return "welcome";
  }
}

/* blocked storage only means a reload starts over */
export function rememberStep(step: Step): void {
  try {
    window.sessionStorage.setItem(KEY, step);
  } catch {
    return;
  }
}
