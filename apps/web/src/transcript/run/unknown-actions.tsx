import { lazy, Suspense, useState, type ReactElement } from "react";

import type { Block } from "../../contract/run/block-contract.ts";
import type { Reconciled } from "../../contract/conversation/reconcile-contract.ts";
import type { ResolveAction } from "../../contract/conversation/reply-contract.ts";
import type { ApiResult } from "../../api/markhor-api.ts";
import { useAppSession } from "../../app/app-context.tsx";
import { runRecoveryAction } from "./recovery-action.ts";

const RecoveryEvidence = lazy(() =>
  import("./recovery-note.tsx").then((module) => ({ default: module.RecoveryEvidence })),
);

type UserBlock = Extract<Block, { kind: "user_text" }>;

type ActionState = { kind: "idle" } | { kind: "working" } | { kind: "failed"; message: string };

/* Mark done, Send again or Cancel for a message whose outcome is unknown */
export function UnknownActions(props: {
  block: UserBlock;
  recovery: Reconciled | null;
}): ReactElement {
  const session = useAppSession();
  const [action, setAction] = useState<ActionState>({ kind: "idle" });
  const commandId = props.block.command_id ?? "";

  async function run(call: () => Promise<ApiResult<unknown>>): Promise<void> {
    setAction({ kind: "working" });

    const outcome = await runRecoveryAction(call);

    setAction(outcome.kind === "done" ? { kind: "idle" } : outcome);
  }

  const resolve = (choice: ResolveAction): Promise<void> =>
    run(() => session.api.resolveCommand(commandId, { action: choice }));

  const busy = action.kind === "working";
  const isUnknown = props.block.status === "dispatch_unknown";

  return (
    <div className="message-actions">
      {isUnknown && (
        <p className="message-hint">
          The agent may or may not have run this. Nothing is re-sent on its own.
        </p>
      )}
      {isUnknown && (
        <Suspense fallback={null}>
          <RecoveryEvidence recovery={props.recovery} />
        </Suspense>
      )}
      {isUnknown && (
        <button
          type="button"
          className="button small"
          disabled={busy}
          onClick={() => void resolve("mark_done")}
        >
          Mark done
        </button>
      )}
      {isUnknown && (
        <button
          type="button"
          className="button small"
          disabled={busy}
          onClick={() => void run(() => session.api.sendAgain(commandId))}
        >
          Send again as new message
        </button>
      )}
      <button
        type="button"
        className="button small quiet"
        disabled={busy}
        onClick={() => void resolve("cancel")}
      >
        Cancel
      </button>
      {action.kind === "failed" && (
        <span className="message-error" role="alert">
          {action.message}
        </span>
      )}
    </div>
  );
}
