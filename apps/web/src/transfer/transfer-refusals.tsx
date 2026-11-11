import type { ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import type { TransferPreview } from "../contract/transfer/transfer-preview-contract.ts";
import { TransferPushFirst } from "./transfer-push-first.tsx";
import { refusalLines } from "./transfer-plan-text.ts";
import { needsAction } from "./transfer-rules.ts";

export function TransferRefusals(props: {
  preview: TransferPreview;
  sourceLabel: string;
  targetLabel: string;
  sourceSession: AppSession;
  conversationId: string;
  onFixed(): void;
  onAddProject(): void;
}): ReactElement | null {
  const { preview } = props;

  if (preview.refusals.length === 0) {
    return null;
  }

  return (
    <section className="transfer-refusals" aria-label="Why this move is blocked">
      <ul className="transfer-lines">
        {refusalLines(preview, props.sourceLabel, props.targetLabel).map((line) => (
          <li key={line}>{line}</li>
        ))}
      </ul>
      {needsAction(preview, "push") && (
        <TransferPushFirst
          session={props.sourceSession}
          conversationId={props.conversationId}
          onPushed={props.onFixed}
        />
      )}
      {needsAction(preview, "add-project") && (
        <div className="transfer-fix">
          <button type="button" className="button small" onClick={props.onAddProject}>
            Add project
          </button>
        </div>
      )}
    </section>
  );
}
