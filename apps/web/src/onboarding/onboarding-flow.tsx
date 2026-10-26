import { useEffect, useMemo, useRef, useState, type KeyboardEvent, type ReactElement } from "react";

import { themeStore } from "../theme/theme-store.ts";
import { useThemeState } from "../theme/use-theme-choice.ts";
import { continueModel } from "./onboarding-agents-model.ts";
import { OnboardingFooterBar } from "./onboarding-footer-bar.tsx";
import { footerModel, type PrimaryAction } from "./onboarding-footer.ts";
import { OnboardingFrame } from "./onboarding-frame.tsx";
import type { OnboardingRecord } from "./onboarding-record.ts";
import { keyAction, targetFacts } from "./onboarding-keys.ts";
import { stepLine } from "./onboarding-lines.ts";
import type { OnboardingProjectItem } from "./onboarding-project.tsx";
import {
  flowSteps,
  positionOf,
  resolveStep,
  stepAfter,
  stepAnnouncement,
  stepBefore,
  STEP_TITLE,
  type StepId,
} from "./onboarding-steps.ts";
import { StepBody, stepMark } from "./onboarding-step-view.tsx";
import { onboardingSummary } from "./onboarding-summary-lines.ts";
import { canShowNotifications, useFlowKind } from "./use-onboarding-device.ts";
import { useMachineInfos } from "./use-onboarding-machines.ts";
import { useOnboardingScan } from "./use-onboarding-scan.ts";
import { onboardingStore } from "./use-onboarding-record.ts";
import "../styles/onboarding.css";
import "../styles/onboarding-ends.css";
import "../styles/onboarding-steps.css";
import "../styles/onboarding-detail.css";

export type OnboardingFlowProps = {
  step: StepId;
  projects: readonly OnboardingProjectItem[];
  chatIds: ReadonlyMap<string, string>;
  onShowTerminal(chatId: string): void;
  onStartChat(project: OnboardingProjectItem): void;
  onAddProject(): void;
};

function useModalDialog(): React.RefObject<HTMLDialogElement | null> {
  const dialog = useRef<HTMLDialogElement>(null);

  useEffect(() => {
    const element = dialog.current;

    element?.showModal();
    return () => element?.close();
  }, []);

  return dialog;
}

/* a rerun stays a rerun while it moves; the rest is automatic */
function modeOf(record: OnboardingRecord): { rerun: true } | { auto: true } {
  return record.kind === "running" && record.rerun === true ? { rerun: true } : { auto: true };
}

function finish(then: () => void): void {
  onboardingStore.save({ kind: "done" });
  then();
}

/* the lazy chunk: setup runs here, and is never loaded again once done */
export function OnboardingFlow(props: OnboardingFlowProps): ReactElement {
  const dialog = useModalDialog();
  const kind = useFlowKind();
  const steps = useMemo(() => flowSteps(kind, canShowNotifications()), [kind]);
  const step = resolveStep(steps, props.step);
  const infos = useMachineInfos();
  const scan = useOnboardingScan(infos, step !== "welcome");
  const look = useThemeState();
  const [adding, setAdding] = useState(false);
  const first = props.projects[0];
  const model = footerModel({
    step,
    agents: continueModel(scan.machines),
    hasProject: first !== undefined,
    adding,
  });

  function go(to: StepId | null): void {
    if (to !== null) {
      setAdding(false);
      onboardingStore.save({ kind: "running", step: to, ...modeOf(onboardingStore.get()) });
    }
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
            props.onStartChat(first);
          }
        });
        return;
      }
      case "add-project": {
        finish(props.onAddProject);
        return;
      }
    }
  }

  function onKeyDown(event: KeyboardEvent<HTMLDialogElement>): void {
    /* the app's own keys stay quiet behind setup */
    if (event.metaKey || event.ctrlKey) {
      event.stopPropagation();
    }

    const action = keyAction({
      key: event.key,
      step,
      target: targetFacts(event.target),
      defaultPrevented: event.defaultPrevented,
    });

    if (action === "none") {
      return;
    }

    event.preventDefault();

    if (action === "back") {
      go(stepBefore(steps, step));
    } else if (model.primary) {
      primary(model.primary.action);
    }
  }

  const summary = onboardingSummary({
    choice: look.choice,
    themes: themeStore.themes(),
    infos,
    machines: scan.machines,
    projects: props.projects,
  });

  return (
    <dialog
      ref={dialog}
      className="onboarding"
      aria-label="Set up Zenro"
      onKeyDown={onKeyDown}
      onCancel={(event) => event.preventDefault()}
    >
      <p className="visually-hidden" role="status">
        {stepAnnouncement(steps, step)}
      </p>
      <OnboardingFrame
        step={step}
        position={positionOf(steps, step)}
        title={STEP_TITLE[step]}
        line={stepLine(step, { machines: scan.machines, hasProject: first !== undefined })}
        mark={stepMark(step)}
        footer={
          <OnboardingFooterBar
            model={model}
            handlers={{
              onBack: () => go(stepBefore(steps, step)),
              onSkip: () => go(stepAfter(steps, step)),
              onPrimary: primary,
            }}
          />
        }
      >
        <StepBody
          step={step}
          data={{
            kind,
            infos,
            scan,
            chatIds: props.chatIds,
            projects: props.projects,
            adding,
            summary,
            model,
          }}
          actions={{
            onAdding: setAdding,
            onShowTerminal: props.onShowTerminal,
            onPrimary: primary,
            onLater: () => finish(() => undefined),
          }}
        />
      </OnboardingFrame>
    </dialog>
  );
}
