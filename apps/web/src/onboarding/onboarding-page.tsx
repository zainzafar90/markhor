import type { MouseEvent, ReactElement } from "react";

import {
  AgentsPage,
  DonePage,
  LookPage,
  MachinesPage,
  ProjectPage,
  WelcomePage,
} from "./onboarding-pages.tsx";
import type { OnboardingProjectItem } from "./onboarding-project.tsx";
import type { Step } from "./onboarding-steps.ts";
import type { MachineInfo } from "./onboarding-machines-model.ts";
import type { FlowKind } from "./use-onboarding-device.ts";
import type { OnboardingScan } from "./use-onboarding-scan.ts";

export type PageProps = {
  step: Step;
  kind: FlowKind;
  canNotify: boolean;
  infos: readonly MachineInfo[];
  scan: OnboardingScan;
  chatIds: ReadonlyMap<string, string>;
  projects: readonly OnboardingProjectItem[];
  onShowTerminal(chatId: string): void;
  onNext(): void;
  onBack(): void;
  onFinish(): void;
};

function StepBody(props: PageProps): ReactElement | null {
  switch (props.step) {
    case "look":
      return <LookPage />;
    case "machines":
      return <MachinesPage infos={props.infos} />;
    case "agents":
      return (
        <AgentsPage
          scan={props.scan}
          chatIds={props.chatIds}
          onShowTerminal={props.onShowTerminal}
        />
      );
    case "project":
      return <ProjectPage projects={props.projects} />;
    default:
      return null;
  }
}

/* the next step's button sits under a double click */
function once(event: MouseEvent, run: () => void): void {
  if (event.detail < 2) {
    run();
  }
}

function SteppedPage(props: PageProps): ReactElement {
  const skippable = props.step === "project" && props.projects.length === 0;

  return (
    <div className="setup-column">
      <div key={props.step} className="setup-scroll">
        <StepBody {...props} />
      </div>
      <div className="setup-foot">
        <button
          type="button"
          className="button quiet"
          onClick={(event) => once(event, props.onBack)}
        >
          Back
        </button>
        <button
          type="button"
          className={skippable ? "button" : "button primary"}
          onClick={(event) => once(event, props.onNext)}
        >
          {skippable ? "Skip for now" : "Continue"}
        </button>
      </div>
    </div>
  );
}

export function OnboardingPage(props: PageProps): ReactElement {
  if (props.step === "welcome") {
    return <WelcomePage onStart={props.onNext} />;
  }

  if (props.step === "done") {
    return (
      <DonePage
        kind={props.kind}
        canNotify={props.canNotify}
        scan={props.scan}
        projects={props.projects}
        onFinish={props.onFinish}
      />
    );
  }

  return <SteppedPage {...props} />;
}
