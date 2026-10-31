import { useEffect, useRef, type KeyboardEvent, type ReactElement } from "react";

import { keyAction, targetFacts } from "./onboarding-keys.ts";
import { OnboardingPage } from "./onboarding-page.tsx";
import { OnboardingRidge } from "./onboarding-ridge.tsx";
import type { OnboardingProjectItem } from "./onboarding-project.tsx";
import { startSetup } from "./onboarding-start.ts";
import { nextStep, previousStep, stepsFor, type Step } from "./onboarding-steps.ts";
import { canShowNotifications, useFlowKind } from "./use-onboarding-device.ts";
import { useMachineInfos } from "./use-onboarding-machines.ts";
import { onboardingStore } from "./use-onboarding-record.ts";
import { useOnboardingScan } from "./use-onboarding-scan.ts";
import "../styles/onboarding.css";
import "../styles/onboarding-stage.css";
import "../styles/onboarding-ridge.css";
import "../styles/onboarding-hero-tones.css";
import "../styles/onboarding-hero.css";
import "../styles/onboarding-hero-parts.css";
import "../styles/onboarding-rows.css";
import "../styles/onboarding-agents.css";
import "../styles/onboarding-detail.css";
import "../styles/onboarding-motion.css";
import "@fontsource-variable/outfit/wght.css";

export type OnboardingFlowProps = {
  projects: readonly OnboardingProjectItem[];
  chatIds: ReadonlyMap<string, string>;
  onShowTerminal(chatId: string): void;
  onStartChat(project: OnboardingProjectItem): void;
  onAddProject(): void;
  /* host keeps it across terminal trips */
  step: Step;
  onStep(step: Step): void;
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

/* the lazy chunk: setup runs here, and is never loaded again once done */
export function OnboardingFlow(props: OnboardingFlowProps): ReactElement {
  const dialog = useModalDialog();
  const kind = useFlowKind();
  const infos = useMachineInfos();
  const scan = useOnboardingScan(infos, kind === "desktop");
  const steps = stepsFor(kind);
  const { step, onStep: setStep } = props;

  useEffect(() => {
    dialog.current?.querySelector<HTMLElement>("#onboarding-title")?.focus({ preventScroll: true });
    /* oxlint-disable-next-line react/exhaustive-effect-dependencies -- refocus the title each step */
  }, [dialog, step]);

  function start(): void {
    startSetup({
      first: props.projects[0],
      finish: () => {
        onboardingStore.save({ kind: "done" });
        /* a later rerun starts from the welcome */
        setStep("welcome");
      },
      onStartChat: props.onStartChat,
      onAddProject: props.onAddProject,
    });
  }

  function onKeyDown(event: KeyboardEvent<HTMLDialogElement>): void {
    /* the app's own keys stay quiet behind setup */
    if (event.metaKey || event.ctrlKey) {
      event.stopPropagation();
    }

    const action = keyAction({
      key: event.key,
      target: targetFacts(event.target),
      defaultPrevented: event.defaultPrevented,
    });

    if (action === "start") {
      event.preventDefault();

      if (step === "done") {
        start();
      } else {
        setStep(nextStep(steps, step));
      }
    }
  }

  return (
    <dialog
      ref={dialog}
      className="onboarding"
      aria-labelledby="onboarding-title"
      onKeyDown={onKeyDown}
      onCancel={(event) => event.preventDefault()}
    >
      <OnboardingRidge steps={steps} step={step} />
      <OnboardingPage
        step={step}
        kind={kind}
        canNotify={canShowNotifications()}
        infos={infos}
        scan={scan}
        chatIds={props.chatIds}
        projects={props.projects}
        onShowTerminal={props.onShowTerminal}
        onNext={() => setStep(nextStep(steps, step))}
        onBack={() => setStep(previousStep(steps, step))}
        onFinish={start}
      />
    </dialog>
  );
}
