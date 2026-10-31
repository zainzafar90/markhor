import type { ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { useNow } from "../conversations/use-now.ts";
import type { GitStatusReply } from "../contract/git/git-status-contract.ts";
import { BranchMenu } from "./branch-menu.tsx";
import type { MergeMethod } from "../contract/git/git-action-contract.ts";
import { useCommitDraft } from "./commit-draft.ts";
import { CommitBox } from "./commit-box.tsx";
import { MergeSplitButton } from "./merge-split-button.tsx";
import { progressLabel } from "./git-progress.ts";
import { setPrTarget } from "../pull-requests/pane/pr-target-store.ts";
import { ShipResult } from "./ship-result.tsx";
import { ageLabel, barFacts, prChip, shipActions, type ShipActionId } from "./ship-actions.ts";
import { useGitProgress } from "./use-git-progress.ts";
import type { GitBar } from "./use-git-status.ts";
import { mergeRequest } from "./ship-request.ts";
import { useGitAction } from "./use-git-action.ts";

function ShipFacts(props: {
  status: GitStatusReply;
  conversationId: string;
  onOpenPr(): void;
}): ReactElement {
  const chip = prChip(props.status);
  const { pr } = props.status;

  return (
    <div className="ship-facts">
      {barFacts(props.status).map((fact) => (
        <span key={fact.key} className={`ship-chip ship-${fact.tone} tabular`}>
          {fact.text}
        </span>
      ))}
      {chip && pr && (
        <button
          type="button"
          className={`ship-chip ship-${chip.tone} pr-link`}
          data-testid="pr-chip"
          onClick={() => {
            setPrTarget(props.conversationId, { number: pr.number, head: pr.head });
            props.onOpenPr();
          }}
        >
          {chip.text}
        </button>
      )}
    </div>
  );
}

/* branch → base, counts, PR and one button per action that applies */
export function ShipBar(props: {
  conversationId: string;
  title: string;
  envLabel: string;
  online: boolean;
  bar: GitBar;
  canSwitch: boolean;
  onOpenPr(): void;
}): ReactElement {
  const session = useAppSession();
  const { status } = props.bar;
  const [draft, setDraft] = useCommitDraft(session.environment.key, props.conversationId);
  const { state, run, answer, reset } = useGitAction(session, props.conversationId, {
    envLabel: props.envLabel,
    baseBranch: status?.base_branch,
  });
  const note = useGitProgress(props.conversationId);
  const now = useNow(15_000);
  const progress = progressLabel(note, now);
  const busy = state.kind === "running" || progress !== null;

  if (status === null) {
    return (
      <p className="panel-muted" role="status">
        {props.bar.error ?? "Reading git…"}
      </p>
    );
  }

  const context = { envLabel: props.envLabel, online: props.online };
  const merge = (method: MergeMethod): void => {
    const request = status.pr && mergeRequest(status.pr, method);

    if (request) {
      run(request);
    }
  };
  const press = (id: ShipActionId): void => {
    if (id === "commit") {
      setDraft(draft ?? { edited: null, unticked: [] });
    } else if (id === "publish") {
      run({ action: "publish", body: { message: null, confirmed: false } });
    } else if (id === "pr") {
      run({ action: "pr", body: { title: null, body: null } });
    } else if (id === "push") {
      run({ action: "push", body: { confirmed: false, branch_off: false } });
    }
  };

  return (
    <div className="ship-bar">
      <div className="ship-branch panel-mono">
        <span>{status.branch ?? "detached HEAD"}</span>
        {status.base_branch !== status.branch && (
          <span className="panel-muted"> → {status.base_branch}</span>
        )}
        {!props.online && (
          <span className="panel-muted"> · as of {ageLabel(props.bar.updatedAt, now)}</span>
        )}
      </div>
      <ShipFacts status={status} conversationId={props.conversationId} onOpenPr={props.onOpenPr} />
      <div className="ship-actions">
        {shipActions(status, context).map((each) =>
          each.id === "merge" ? (
            <MergeSplitButton
              key={each.id}
              conversationId={props.conversationId}
              reason={each.reason}
              busy={busy}
              onMerge={merge}
            />
          ) : (
            <button
              key={each.id}
              type="button"
              className={`button${each.id === "publish" ? " primary" : ""}`}
              disabled={each.reason !== null || busy}
              title={each.reason ?? undefined}
              aria-describedby={each.reason ? `ship-why-${each.id}` : undefined}
              onClick={() => press(each.id)}
            >
              {each.label}
              {each.reason && (
                <span id={`ship-why-${each.id}`} className="visually-hidden">
                  {" "}
                  unavailable: {each.reason}
                </span>
              )}
            </button>
          ),
        )}
        {props.canSwitch && (
          <BranchMenu
            conversationId={props.conversationId}
            current={status.branch}
            disabled={busy || !props.online}
            onSwitch={(name) => run({ action: "switch", body: { name } })}
            onCreate={(name) => run({ action: "branch", body: { name } })}
          />
        )}
      </div>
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
    </div>
  );
}
