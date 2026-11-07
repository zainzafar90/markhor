import { useCallback, useState, type ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { sendChatMessage } from "../composer/composer-send.ts";
import type { ChatSetting } from "../models/use-chat-setting.ts";
import { ApprovalActions } from "../approvals/approval-actions.tsx";
import { approvalCardView } from "../approvals/approval-card-state.ts";
import { useApprovalDecision } from "../approvals/use-approval-decision.ts";
import { useApprovalKeys } from "../approvals/use-approval-keys.ts";
import type { Decision } from "../contract/run/approval-contract.ts";
import type { Block } from "../contract/run/block-contract.ts";
import { useOldestAwaiting } from "../transcript/view/transcript-hooks.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";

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

  const answer = useCallback(
    (decision: Decision): void => {
      decide(decision);

      if (decision === "allow") {
        choose("off");
      }
    },
    [decide, choose],
  );

  useApprovalKeys(
    owner && view.kind === "pending" && view.sending === null,
    { session: false },
    answer,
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
      onDecide={answer}
    />
  );
}

export function PlanImplementNow(props: {
  store: TranscriptStore;
  plan: ChatSetting;
}): ReactElement {
  const session = useAppSession();
  const [error, setError] = useState<string | null>(null);

  function implement(): void {
    const result = sendChatMessage(session, props.store, "Implement the plan.");

    if (result.kind === "sent") {
      props.plan.choose("off");
    }

    setError(result.kind === "failed" ? result.message : null);
  }

  return (
    <>
      <div className="agent-card-actions">
        <button type="button" className="button primary" onClick={implement}>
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
