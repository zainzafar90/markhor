import {
  lazy,
  Suspense,
  useEffect,
  useMemo,
  useState,
  useSyncExternalStore,
  type ReactElement,
} from "react";

import type { ConversationCreator } from "../conversations/use-conversation-creator.ts";
import type { WorkspaceIndex } from "../shell/use-workspace-index.ts";
import { gateDecision } from "./onboarding-gate.ts";
import { isAutomatic } from "./onboarding-record.ts";
import { readStep, rememberStep } from "./onboarding-step-memory.ts";
import type { Step } from "./onboarding-steps.ts";
import { projectsOf, firstChatIds } from "./onboarding-index.ts";
import { onboardingStore, useOnboardingRecord } from "./use-onboarding-record.ts";
import { useOnboardingChats } from "./use-onboarding-chats.ts";
import "../styles/onboarding-resume.css";

const OnboardingFlow = lazy(() =>
  import("./onboarding-flow.tsx").then((module) => ({ default: module.OnboardingFlow })),
);

export type OnboardingHostProps = {
  index: WorkspaceIndex;
  /* mock only: start setup even on a server with chats */
  force: boolean;
  creator: ConversationCreator;
  onOpenChat(chatId: string): void;
  onShowTerminal(chatId: string): void;
  onAddProject(): void;
};

/* the gate: setup loads only for a fresh device or a re-run */
export function OnboardingHost(props: OnboardingHostProps): ReactElement | null {
  const { index, force } = props;
  const record = useOnboardingRecord();
  const [away, setAway] = useState(false);
  const [step, setStep] = useState<Step>(readStep);
  const unsaved = useSyncExternalStore(onboardingStore.subscribe, onboardingStore.unsaved);
  const chats = useOnboardingChats(index, record.kind === "none" || record.kind === "running");
  const decision = gateDecision({
    record,
    chats,
  });
  const projects = useMemo(() => projectsOf(index.envs), [index.envs]);
  const chatIds = useMemo(() => firstChatIds(index.envs), [index.envs]);

  useEffect(() => {
    if (force && onboardingStore.get().kind !== "running") {
      onboardingStore.restart();
    }
  }, [force]);

  useEffect(() => {
    if (decision.kind === "finish-silently" && isAutomatic(onboardingStore.get())) {
      onboardingStore.save({ kind: "done" });
    }
  }, [decision.kind]);

  if (decision.kind === "offer-resume") {
    return (
      <button
        type="button"
        className="button primary onboarding-resume"
        onClick={() => onboardingStore.save({ kind: "running", rerun: true })}
      >
        Resume setup
      </button>
    );
  }

  if (decision.kind !== "show") {
    return unsaved ? (
      <p role="alert">This browser would not save setup. It may appear again after reload.</p>
    ) : null;
  }

  if (away) {
    return (
      <button
        type="button"
        className="button primary onboarding-resume"
        onClick={() => setAway(false)}
      >
        Back to setup
      </button>
    );
  }

  return (
    <Suspense fallback={null}>
      <OnboardingFlow
        step={step}
        onStep={(next) => {
          rememberStep(next);
          setStep(next);
        }}
        projects={projects}
        chatIds={chatIds}
        onShowTerminal={(chatId) => {
          setAway(true);
          props.onShowTerminal(chatId);
        }}
        onStartChat={(project) =>
          props.onOpenChat(
            props.creator.create({
              envKey: project.envKey,
              harness: null,
              projectId: project.projectId,
              mode: null,
            }),
          )
        }
        onAddProject={props.onAddProject}
      />
    </Suspense>
  );
}
