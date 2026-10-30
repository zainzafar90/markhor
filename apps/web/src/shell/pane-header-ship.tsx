import type { ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { useNow } from "../conversations/use-now.ts";
import { useCommitDraft } from "../git/commit-draft.ts";
import { CommitBox } from "../git/commit-box.tsx";
import { progressLabel } from "../git/git-progress.ts";
import {
  headerShip,
  shipActions,
  type ShipAction,
  type ShipActionId,
} from "../git/ship-actions.ts";
import { ShipResult } from "../git/ship-result.tsx";
import { useGitAction } from "../git/use-git-action.ts";
import { useGitProgress } from "../git/use-git-progress.ts";
import type { GitBar } from "../git/use-git-status.ts";
import "../styles/desktop-header.css";

function actionOf(actions: readonly ShipAction[], id: ShipActionId): ShipAction | undefined {
  return actions.find((each) => each.id === id);
}

/* Commit opens the message box; Push runs at once */
export function HeaderShip(props: {
  conversationId: string;
  title: string;
  envLabel: string;
  online: boolean;
  bar: GitBar;
}): ReactElement | null {
  const session = useAppSession();
  const { status } = props.bar;
  const [draft, setDraft] = useCommitDraft(session.environment.key, props.conversationId);
  const committing = draft !== null;
  const { state, run, answer, reset } = useGitAction(session, props.conversationId, {
    envLabel: props.envLabel,
    baseBranch: status?.base_branch,
  });
  const note = useGitProgress(props.conversationId);
  const progress = progressLabel(note, useNow(15_000));
  const busy = state.kind === "running" || progress !== null;

  if (status === null) {
    return null;
  }

  const actions = shipActions(status, { envLabel: props.envLabel, online: props.online });
  const commit = actionOf(actions, "commit");
  const push = actionOf(actions, "push");
  const feedback = state.kind !== "idle" || progress !== null;
  const offered = headerShip(status);

  return (
    <>
      {commit && offered.commit && (
        <button
          type="button"
          className="button small primary header-ship"
          disabled={commit.reason !== null || busy}
          title={commit.reason ?? undefined}
          aria-expanded={committing}
          onClick={() => setDraft(committing ? null : { edited: null, unticked: [] })}
        >
          Commit
        </button>
      )}
      {push && offered.push && (
        <button
          type="button"
          className={`button small header-ship${offered.commit ? "" : " primary"}`}
          disabled={push.reason !== null || busy}
          title={push.reason ?? undefined}
          onClick={() => run({ action: "push", body: { confirmed: false, branch_off: false } })}
        >
          Push
        </button>
      )}
      {(committing || feedback) && (
        <div className="header-pop">
          {draft !== null && (
            <CommitBox
              title={props.title}
              draft={draft}
              onDraft={setDraft}
              files={status.files}
              truncated={status.files_truncated}
              busy={busy}
              onCancel={() => setDraft(null)}
              onCommit={(body) => {
                setDraft(null);
                run({ action: "commit", body });
              }}
            />
          )}
          <ShipResult state={state} progress={progress} onAnswer={answer} onDismiss={reset} />
          {(state.kind === "done" || state.kind === "failed") && (
            <button type="button" className="button small quiet" onClick={reset}>
              Dismiss
            </button>
          )}
        </div>
      )}
    </>
  );
}
