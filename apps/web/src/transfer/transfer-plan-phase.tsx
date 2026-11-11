import { useId, type ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import type { TargetAccount } from "../contract/transfer/transfer-preview-contract.ts";
import { TransferPlanView } from "./transfer-plan-view.tsx";
import { TransferRefusals } from "./transfer-refusals.tsx";
import type { MoveEnv } from "./transfer-machines.ts";
import { moveButton, whyIsRepeated } from "./transfer-rules.ts";
import { TransferAccountSelect, TransferTargetSelect } from "./transfer-target-select.tsx";
import type { PreviewState } from "./use-move-preview.ts";

type PlanPhaseProps = {
  conversationId: string;
  targets: readonly MoveEnv[];
  target: MoveEnv;
  targetLocked: boolean;
  preview: PreviewState;
  /* why the last Move did not start */
  startProblem: string | null;
  sourceSession: AppSession;
  accounts: readonly TargetAccount[];
  /* null: the target's Default account */
  accountId: string | null;
  onAccount(accountId: string | null): void;
  onTarget(key: string): void;
  onReload(): void;
  onAddProject(): void;
  onMove(): void;
};

function PreviewBody(props: PlanPhaseProps): ReactElement | null {
  const { preview } = props;

  if (preview.kind === "failed") {
    return (
      <div role="alert" className="transfer-failed">
        <p className="form-error">{preview.message}</p>
        <button type="button" className="button small" onClick={props.onReload}>
          Retry
        </button>
      </div>
    );
  }

  if (preview.kind !== "ready") {
    return (
      <p role="status" className="transfer-checking">
        Checking what moves…
      </p>
    );
  }

  return (
    <>
      <TransferPlanView
        preview={preview.preview}
        sourceLabel={props.sourceSession.environment.label}
        targetLabel={props.target.label}
      />
      <TransferRefusals
        preview={preview.preview}
        sourceLabel={props.sourceSession.environment.label}
        targetLabel={props.target.label}
        sourceSession={props.sourceSession}
        conversationId={props.conversationId}
        onFixed={props.onReload}
        onAddProject={props.onAddProject}
      />
    </>
  );
}

export function TransferPlanPhase(props: PlanPhaseProps): ReactElement {
  const whyId = useId();
  const button = moveButton(props.preview);

  return (
    <div className="transfer-phase">
      <TransferTargetSelect
        targets={props.targets}
        value={props.target.key}
        locked={props.targetLocked}
        onChange={props.onTarget}
      />
      <TransferAccountSelect
        accounts={props.accounts}
        value={props.accountId}
        onChange={props.onAccount}
      />
      <PreviewBody {...props} />
      {props.startProblem !== null && (
        <p className="form-error" role="alert">
          {props.startProblem}
        </p>
      )}
      <div className="modal-actions">
        {!button.enabled && (
          <>
            <p id={whyId} className="visually-hidden">
              {button.reason}
            </p>
            <p className="transfer-why" aria-hidden="true">
              {whyIsRepeated(props.preview) ? "Fix the item above to move." : button.reason}
            </p>
          </>
        )}
        <button
          type="button"
          className="button primary"
          aria-disabled={!button.enabled}
          aria-describedby={button.enabled ? undefined : whyId}
          onClick={() => button.enabled && props.onMove()}
        >
          Move
        </button>
      </div>
    </div>
  );
}
