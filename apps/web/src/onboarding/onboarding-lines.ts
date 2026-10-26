import { agentsLine, type Machine } from "./onboarding-agents-model.ts";
import {
  DONE_NO_PROJECT,
  DONE_WITH_PROJECT,
  LOOK_LINE,
  MACHINES_LINE,
  NOTIFY_LINE,
  PROJECT_LINE,
  WELCOME_LINE,
} from "./onboarding-copy.ts";
import type { StepId } from "./onboarding-steps.ts";

export type LineContext = { machines: readonly Machine[]; hasProject: boolean };

const MANY_MACHINES = "Sign in to any agent you want to use.";

export function stepLine(step: StepId, context: LineContext): string {
  const [only, second] = context.machines;

  switch (step) {
    case "welcome": {
      return WELCOME_LINE;
    }
    case "look": {
      return LOOK_LINE;
    }
    case "machines": {
      return MACHINES_LINE;
    }
    case "agents": {
      return only !== undefined && second === undefined ? agentsLine(only) : MANY_MACHINES;
    }
    case "project": {
      return PROJECT_LINE;
    }
    case "notifications": {
      return NOTIFY_LINE;
    }
    case "done": {
      return context.hasProject ? DONE_WITH_PROJECT : DONE_NO_PROJECT;
    }
  }
}
