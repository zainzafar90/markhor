import type { OnboardingProjectItem } from "./onboarding-project.tsx";

export type StartInput = {
  first: OnboardingProjectItem | undefined;
  finish(): void;
  onStartChat(project: OnboardingProjectItem): void;
  onAddProject(): void;
};

/* start always works; no project means ask */
export function startSetup(input: StartInput): void {
  input.finish();

  if (input.first === undefined) {
    input.onAddProject();
    return;
  }

  input.onStartChat(input.first);
}
