import type { ReactElement } from "react";

import { OnboardingAgents } from "./onboarding-agents.tsx";
import { OnboardingDone, type SummaryLine } from "./onboarding-done.tsx";
import type { FooterModel, PrimaryAction } from "./onboarding-footer.ts";
import { OnboardingLook } from "./onboarding-look.tsx";
import type { MachineInfo } from "./onboarding-machines-model.ts";
import { OnboardingMachines } from "./onboarding-machines.tsx";
import { OnboardingNotify } from "./onboarding-notify.tsx";
import type { DockAgent } from "./objects/agent-marks.ts";
import { PlaqueFigure } from "./objects/plaque-figure.tsx";
import { RackFigure } from "./objects/rack-figure.tsx";
import { OnboardingProject, type OnboardingProjectItem } from "./onboarding-project.tsx";
import type { FlowKind, StepId } from "./onboarding-steps.ts";
import { OnboardingWelcome } from "./onboarding-welcome.tsx";
import type { OnboardingScan } from "./use-onboarding-scan.ts";

export type StepData = {
  kind: FlowKind;
  /* numbered steps this flow has, for the welcome note */
  stepCount: number;
  infos: readonly MachineInfo[];
  scan: OnboardingScan;
  chatIds: ReadonlyMap<string, string>;
  projects: readonly OnboardingProjectItem[];
  adding: boolean;
  summary: readonly SummaryLine[];
  model: FooterModel;
  agent: DockAgent | null;
  showKeys: boolean;
};

export type StepActions = {
  onAdding(adding: boolean): void;
  onShowTerminal(chatId: string): void;
  onPrimary(action: PrimaryAction): void;
  onLater(): void;
  onKeysSeen(): void;
};

/* the one object that stands above the title */
export function stepArt(step: StepId, data: StepData): ReactElement | null {
  if (step === "welcome") {
    return <PlaqueFigure />;
  }

  return step === "done" ? (
    <RackFigure filled={data.projects.length > 0} agent={data.agent} />
  ) : null;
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

      return (
        <OnboardingWelcome
          label={label}
          steps={data.stepCount}
          onStart={() => actions.onPrimary("next")}
        />
      );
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
          showKeys={data.showKeys}
          onSeen={actions.onKeysSeen}
          onPrimary={actions.onPrimary}
          onLater={actions.onLater}
        />
      );
    }
  }
}
