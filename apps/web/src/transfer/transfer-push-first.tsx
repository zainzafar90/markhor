import { useEffect, type ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import { useGitAction } from "../git/use-git-action.ts";

const PUSH = { action: "push", body: { confirmed: false, branch_off: false } } as const;

/* the chat's own git push, on the machine the chat is on */
export function TransferPushFirst(props: {
  session: AppSession;
  conversationId: string;
  onPushed(): void;
}): ReactElement {
  const { session, conversationId, onPushed } = props;
  const { state, run, answer } = useGitAction(session, conversationId, {
    envLabel: session.environment.label,
  });

  useEffect(() => {
    if (state.kind === "done") {
      onPushed();
    }
  }, [state.kind, onPushed]);

  return (
    <div className="transfer-fix">
      <button
        type="button"
        className="button small"
        disabled={state.kind === "running"}
        onClick={() => run(PUSH)}
      >
        {state.kind === "running" ? "Pushing…" : "Push first"}
      </button>
      {state.kind === "confirm" && (
        <p className="transfer-fix-note" role="alert">
          {state.question}{" "}
          <button type="button" className="link-button" onClick={() => answer("confirmed")}>
            Push anyway
          </button>
        </p>
      )}
      {state.kind === "failed" && (
        <p className="form-error" role="alert">
          {state.message}
        </p>
      )}
    </div>
  );
}
