import type { ReactElement } from "react";

import { OnboardingAgents } from "./onboarding-agents.tsx";
import { DoneMark, OnboardingDone, type SummaryLine } from "./onboarding-done.tsx";
import type { FooterModel, PrimaryAction } from "./onboarding-footer.ts";
import { OnboardingLook } from "./onboarding-look.tsx";
import type { MachineInfo } from "./onboarding-machines-model.ts";
import { OnboardingMachines } from "./onboarding-machines.tsx";
import { OnboardingNotify } from "./onboarding-notify.tsx";
import { OnboardingProject, type OnboardingProjectItem } from "./onboarding-project.tsx";
import type { FlowKind, StepId } from "./onboarding-steps.ts";
import { OnboardingWelcome, WelcomeMark } from "./onboarding-welcome.tsx";
import type { OnboardingScan } from "./use-onboarding-scan.ts";

export type StepData = {
  kind: FlowKind;
  infos: readonly MachineInfo[];
  scan: OnboardingScan;
  chatIds: ReadonlyMap<string, string>;
  projects: readonly OnboardingProjectItem[];
  adding: boolean;
  summary: readonly SummaryLine[];
  model: FooterModel;
};

export type StepActions = {
  onAdding(adding: boolean): void;
  onShowTerminal(chatId: string): void;
  onPrimary(action: PrimaryAction): void;
  onLater(): void;
};

export function stepMark(step: StepId): ReactElement | null {
  if (step === "welcome") {
    return <WelcomeMark />;
  }

  return step === "done" ? <DoneMark /> : null;
}

export function StepBody(props: {
  step: StepId;
  data: StepData;
  actions: StepActions;
}): ReactElement | null {
  const { data, actions } = props;

  switch (props.step) {
    case "welcome": {
      const label = data.model.primary?.label ?? "Get started";

      return <OnboardingWelcome label={label} onStart={() => actions.onPrimary("next")} />;
    }
    case "look": {
      return <OnboardingLook />;
    }
    case "machines": {
      return <OnboardingMachines infos={data.infos} />;
    }
    case "agents": {
      return (
        <OnboardingAgents
          scan={data.scan}
          chatIds={data.chatIds}
          onShowTerminal={actions.onShowTerminal}
        />
      );
    }
    case "project": {
      return (
        <OnboardingProject
          projects={data.projects}
          adding={data.adding}
          onAdding={actions.onAdding}
        />
      );
    }
    case "notifications": {
      return <OnboardingNotify kind={data.kind} />;
    }
    case "done": {
      return (
        <OnboardingDone
          lines={data.summary}
          model={data.model}
          onPrimary={actions.onPrimary}
          onLater={actions.onLater}
        />
      );
    }
  }
}
