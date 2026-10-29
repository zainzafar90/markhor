import { useState } from "react";

import type { PrimaryAction } from "./onboarding-footer.ts";
import type { OnboardingProjectItem } from "./onboarding-project.tsx";
import { markKeysSeen } from "./onboarding-keys-seen.ts";
import { runMode } from "./onboarding-run-mode.ts";
import { stepAfter, stepBefore, type StepId } from "./onboarding-steps.ts";
import { onboardingStore } from "./use-onboarding-record.ts";

export type RunInput = {
  steps: readonly StepId[];
  step: StepId;
  first: OnboardingProjectItem | undefined;
  onStartChat(project: OnboardingProjectItem): void;
  onAddProject(): void;
};

export type OnboardingRun = {
  adding: boolean;
  setAdding(adding: boolean): void;
  skipped: ReadonlySet<StepId>;
  back(): void;
  skip(): void;
  primary(action: PrimaryAction): void;
  later(): void;
  keysSeen(): void;
};

/* finishing from the done step means the keys card was on screen */
function finish(then: () => void): void {
  onboardingStore.save({ kind: "done", keysSeen: true });
  then();
}

function saveKeysSeen(): void {
  const record = markKeysSeen(onboardingStore.get());

  if (record !== null) {
    onboardingStore.save(record);
  }
}

/* where the setup goes next, and what each button does */
export function useOnboardingRun(input: RunInput): OnboardingRun {
  const { steps, step, first } = input;
  const [adding, setAdding] = useState(false);
  const [skipped, setSkipped] = useState<ReadonlySet<StepId>>(new Set());

  function go(to: StepId | null): void {
    if (to === null) {
      return;
    }

    setAdding(false);
    setSkipped((now) => new Set([...now].filter((id) => id !== to)));
    onboardingStore.save({
      kind: "running",
      step: to,
      ...runMode(onboardingStore.get()),
    });
  }

  function primary(action: PrimaryAction): void {
    switch (action) {
      case "next": {
        go(stepAfter(steps, step));
        return;
      }
      case "add-folder": {
        setAdding(true);
        return;
      }
      case "start-chat": {
        finish(() => {
          if (first) {
            input.onStartChat(first);
          }
        });
        return;
      }
      case "add-project": {
        finish(input.onAddProject);
        return;
      }
    }
  }

  function skip(): void {
    setSkipped((now) => new Set([...now, step]));
    go(stepAfter(steps, step));
  }

  return {
    adding,
    setAdding,
    skipped,
    back: () => go(stepBefore(steps, step)),
    skip,
    primary,
    later: () => finish(() => undefined),
    keysSeen: saveKeysSeen,
  };
}
