import { useEffect, useRef, useState, useSyncExternalStore, type ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { sendChatMessage } from "../composer/composer-send.ts";
import type { ChatSetting } from "../models/use-chat-setting.ts";
import { ApprovalActions } from "../approvals/approval-actions.tsx";
import { approvalCardView } from "../approvals/approval-card-state.ts";
import { useApprovalDecision } from "../approvals/use-approval-decision.ts";
import { useApprovalKeys } from "../approvals/use-approval-keys.ts";
import type { Block } from "../contract/run/block-contract.ts";
import { useOldestAwaiting } from "../transcript/view/transcript-hooks.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { createImplementFlow } from "./plan-implement-flow.ts";
import { implementStep, turnsPlanOff } from "./plan-implement-model.ts";

type ApprovalBlock = Extract<Block, { kind: "approval" }>;

export function PlanApprovalActions(props: {
  store: TranscriptStore;
  approval: ApprovalBlock;
  plan: ChatSetting;
}): ReactElement | null {
  const { store, approval, plan } = props;
  const { local, decide } = useApprovalDecision(store, approval.block_id, approval.approval_id);
  const view = approvalCardView(approval.status, local);
  const owner = useOldestAwaiting(store) === approval.block_id;
  const { choose } = plan;

  const seen = useRef<ApprovalBlock["status"] | null>(null);

  useEffect(() => {
    if (turnsPlanOff(seen.current, approval.status)) {
      choose("off");
    }

    seen.current = approval.status;
  }, [approval.status, choose]);

  useApprovalKeys(
    owner && view.kind === "pending" && view.sending === null,
    { session: false },
    decide,
  );

  if (view.kind !== "pending") {
    return null;
  }

  return (
    <ApprovalActions
      plan
      sending={view.sending}
      error={view.error}
      canAllowSession={false}
      onDecide={decide}
    />
  );
}

export function PlanImplementNow(props: {
  store: TranscriptStore;
  plan: ChatSetting;
}): ReactElement | null {
  const session = useAppSession();
  const { store } = props;
  const [flow] = useState(() =>
    createImplementFlow(() => sendChatMessage(session, store, "Implement the plan.")),
  );
  const { waiting, error } = useSyncExternalStore(flow.subscribe, flow.snapshot);
  const { shown, change, choose } = props.plan;
  const step = waiting ? implementStep(shown, change) : "wait";
  const saveError = change.kind === "failed" ? change.message : null;

  useEffect(() => {
    flow.settle(step, saveError);
  }, [flow, step, saveError]);

  function implement(): void {
    flow.start();
    choose("off");
  }

  if (!waiting && shown !== "on") {
    return null;
  }

  return (
    <>
      <div className="agent-card-actions">
        <button
          type="button"
          className="button primary"
          aria-disabled={waiting}
          onClick={waiting ? undefined : implement}
        >
          Implement
        </button>
      </div>
      {error !== null && (
        <p className="agent-card-note approval-error" role="alert">
          {error}
        </p>
      )}
    </>
  );
}
