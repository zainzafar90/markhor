import { useEffect, useMemo, useRef, type KeyboardEvent, type ReactElement } from "react";

import { StatusRing } from "../status/status-ring.tsx";
import { themeStore } from "../theme/theme-store.ts";
import { useThemeState } from "../theme/use-theme-choice.ts";
import { continueModel } from "./onboarding-agents-model.ts";
import { OnboardingFooterBar } from "./onboarding-footer-bar.tsx";
import { footerModel } from "./onboarding-footer.ts";
import { OnboardingFrame } from "./onboarding-frame.tsx";
import { keysSeen } from "./onboarding-keys-seen.ts";
import { keyAction, targetFacts } from "./onboarding-keys.ts";
import { WELCOME_ACCENT } from "./onboarding-copy.ts";
import { stepLine } from "./onboarding-lines.ts";
import { railItems } from "./onboarding-rail.ts";
import type { OnboardingProjectItem } from "./onboarding-project.tsx";
import {
  flowSteps,
  positionOf,
  resolveStep,
  stepAnnouncement,
  STEP_TITLE,
  type StepId,
} from "./onboarding-steps.ts";
import { StepBody, type StepData } from "./onboarding-step-view.tsx";
import { onboardingSummary } from "./onboarding-summary-lines.ts";
import { hasNativeNotices } from "../notifications/notify-native.ts";
import { canShowNotifications, useFlowKind } from "./use-onboarding-device.ts";
import { useMachineInfos } from "./use-onboarding-machines.ts";
import { useOnboardingRun } from "./use-onboarding-run.ts";
import { useOnboardingScan } from "./use-onboarding-scan.ts";
import { useOnboardingRecord } from "./use-onboarding-record.ts";
import "../styles/onboarding.css";
import "../styles/onboarding-rail.css";
import "@fontsource-variable/outfit/wght.css";
import "../styles/onboarding-footer.css";
import "../styles/onboarding-ends.css";
import "../styles/onboarding-steps.css";
import "../styles/onboarding-hero-tones.css";
import "../styles/onboarding-hero.css";
import "../styles/onboarding-hero-parts.css";
import "../styles/onboarding-rows.css";
import "../styles/onboarding-machines.css";
import "../styles/onboarding-detail.css";
import "../styles/onboarding-look.css";
import "../styles/onboarding-motion.css";
import "../styles/onboarding-welcome.css";
import "../styles/onboarding-welcome-paper.css";

export type OnboardingFlowProps = {
  step: StepId;
  projects: readonly OnboardingProjectItem[];
  projectsKnown: boolean;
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

function fieldFor(step: StepId): "welcome" | "done" | null {
  return step === "welcome" || step === "done" ? step : null;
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
  const record = useOnboardingRecord();
  const first = props.projects[0];
  const run = useOnboardingRun({
    steps,
    step,
    first,
    onStartChat: props.onStartChat,
    onAddProject: props.onAddProject,
  });
  const model = footerModel({
    step,
    agents: continueModel(scan.machines),
    hasProject: first !== undefined,
    adding: run.adding,
  });
  const rail = railItems(steps, step, run.skipped);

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
      run.back();
    } else if (model.primary) {
      run.primary(model.primary.action);
    }
  }

  const summary = onboardingSummary({
    choice: look.choice,
    themes: themeStore.themes(),
    infos,
    machines: scan.machines,
    projects: props.projects,
    projectsKnown: props.projectsKnown,
  });

  const data: StepData = {
    kind,
    stepCount: rail.length,
    infos,
    scan,
    chatIds: props.chatIds,
    projects: props.projects,
    adding: run.adding,
    summary,
    model,
    showKeys: !keysSeen(record),
  };

  return (
    <dialog
      ref={dialog}
      className="onboarding"
      data-step={step}
      aria-label="Set up Markhor"
      onKeyDown={onKeyDown}
      onCancel={(event) => event.preventDefault()}
    >
      <p className="visually-hidden" role="status">
        {stepAnnouncement(steps, step)}
      </p>
      <OnboardingFrame
        step={step}
        position={positionOf(steps, step)}
        rail={rail}
        title={STEP_TITLE[step]}
        titleMark={step === "done" ? <StatusRing status="done" decorative /> : undefined}
        accent={step === "welcome" ? WELCOME_ACCENT : undefined}
        line={stepLine(step, {
          machines: scan.machines,
          hasProject: first !== undefined,
          nativeNotices: hasNativeNotices(),
        })}
        field={fieldFor(step)}
        footer={
          <OnboardingFooterBar
            model={model}
            handlers={{ onBack: run.back, onSkip: run.skip, onPrimary: run.primary }}
          />
        }
      >
        <StepBody
          step={step}
          data={data}
          actions={{
            onAdding: run.setAdding,
            onShowTerminal: props.onShowTerminal,
            onPrimary: run.primary,
            onLater: run.later,
            onKeysSeen: run.keysSeen,
          }}
        />
      </OnboardingFrame>
    </dialog>
  );
}
