import type { ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import type { TransferPreview } from "../contract/transfer/transfer-preview-contract.ts";
import { TransferPushFirst } from "./transfer-push-first.tsx";
import { needsAction } from "./transfer-rules.ts";

/* every refusal with its reason; the fixable ones come with the fix */
export function TransferRefusals(props: {
  preview: TransferPreview;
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
        {preview.refusals.map((refusal) => (
          <li key={refusal.reason}>{refusal.message}</li>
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
