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
import { Tooltip } from "../ui/tooltip.tsx";
import "../styles/desktop-header.css";

function commitTip(count: number): string {
  return `Commit ${count} ${count === 1 ? "file" : "files"}`;
}

function CommitIcon(): ReactElement {
  return (
    <svg
      viewBox="0 0 16 16"
      width="16"
      height="16"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.5"
      aria-hidden="true"
    >
      <circle cx="8" cy="8" r="2.8" />
      <path d="M1.5 8h3.7M10.8 8h3.7" />
    </svg>
  );
}

function PushIcon(): ReactElement {
  return (
    <svg
      viewBox="0 0 16 16"
      width="16"
      height="16"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.5"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <path d="M8 13V3M4 7l4-4 4 4" />
    </svg>
  );
}

function actionOf(actions: readonly ShipAction[], id: ShipActionId): ShipAction | undefined {
  return actions.find((each) => each.id === id);
}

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
        <Tooltip label={commit.reason ?? commitTip(status.uncommitted)}>
          <button
            type="button"
            className="icon-button header-ship"
            aria-label={`Commit ${status.uncommitted} ${status.uncommitted === 1 ? "file" : "files"}`}
            aria-disabled={commit.reason !== null || busy || undefined}
            aria-expanded={committing}
            onClick={() => {
              if (commit.reason === null && !busy) {
                setDraft(committing ? null : { edited: null, unticked: [] });
              }
            }}
          >
            <CommitIcon />
            <span className="header-ship-count" aria-hidden="true">
              {status.uncommitted}
            </span>
          </button>
        </Tooltip>
      )}
      {push && offered.push && (
        <Tooltip label={push.reason ?? "Push"}>
          <button
            type="button"
            className="icon-button header-ship"
            aria-label="Push"
            aria-disabled={push.reason !== null || busy || undefined}
            onClick={() => {
              if (push.reason === null && !busy) {
                run({ action: "push", body: { confirmed: false, branch_off: false } });
              }
            }}
          >
            <PushIcon />
          </button>
        </Tooltip>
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
