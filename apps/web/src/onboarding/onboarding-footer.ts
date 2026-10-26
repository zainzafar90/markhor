import type { ContinueModel } from "./onboarding-agents-model.ts";
import type { StepId } from "./onboarding-steps.ts";

export type PrimaryAction = "next" | "add-folder" | "start-chat" | "add-project";

export type Primary = { label: string; action: PrimaryAction; reason: string | null };

export type FooterModel = {
  back: boolean;
  skip: boolean;
  /* null: the step supplies its own button */
  primary: Primary | null;
  later: boolean;
};

export type FooterInput = {
  step: StepId;
  agents: ContinueModel;
  hasProject: boolean;
  adding: boolean;
};

const SKIPPABLE: readonly StepId[] = ["machines", "agents", "project", "notifications"];

function plain(label: string, action: PrimaryAction): Primary {
  return { label, action, reason: null };
}

function primaryOf(input: FooterInput): Primary | null {
  switch (input.step) {
    case "welcome": {
      return plain("Get started", "next");
    }
    case "agents": {
      return { label: input.agents.label, action: "next", reason: input.agents.reason };
    }
    case "project": {
      if (input.hasProject) {
        return plain("Continue", "next");
      }

      return input.adding ? null : plain("Add a folder", "add-folder");
    }
    case "done": {
      return input.hasProject
        ? plain("Start a chat", "start-chat")
        : plain("Add a project", "add-project");
    }
    default: {
      return plain("Continue", "next");
    }
  }
}

export function footerModel(input: FooterInput): FooterModel {
  const { step } = input;

  return {
    back: step !== "welcome" && step !== "done",
    skip: SKIPPABLE.includes(step),
    primary: primaryOf(input),
    later: step === "done" && !input.hasProject,
  };
}
