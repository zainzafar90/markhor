import { useQuery } from "@tanstack/react-query";
import type { ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { CloseIcon } from "../art/icon.tsx";
import { useEnvironmentStatuses } from "../environments/environments-context.tsx";
import { gitStatusQuery } from "../git/use-git-status.ts";
import { CommentTargetContext } from "../reply-comments/comment-target-context.ts";
import { useMainView } from "../shell/use-main-view.ts";
import { PrDetailView } from "./pr-detail-view.tsx";
import { setPrTarget, usePrTarget, type PrTarget } from "./pr-target-store.ts";

function useShownPr(conversationId: string, enabled: boolean): PrTarget | null {
  const session = useAppSession();
  const chosen = usePrTarget(conversationId);
  const status = useQuery({ ...gitStatusQuery(session, conversationId), enabled });
  const pr = status.data?.pr ?? null;

  if (chosen !== null) {
    return chosen;
  }

  return pr === null ? null : { number: pr.number, head: pr.head };
}

export function PrPane(props: {
  conversationId: string;
  projectId: string | null;
  envLabel: string;
  onBack(): void;
  onClose?(): void;
}): ReactElement {
  const session = useAppSession();
  const statuses = useEnvironmentStatuses();
  const [, showView] = useMainView();
  const { conversationId, projectId } = props;
  const target = useShownPr(conversationId, projectId !== null);
  const envKey = session.environment.key;
  const online = (statuses.get(envKey) ?? "connecting") === "online";

  return (
    <aside className="diff-pane pr-pane" aria-label="Pull request" data-testid="pr-pane">
      <header className="session-panel-head">
        <button type="button" className="button small quiet" onClick={props.onBack}>
          ← Session
        </button>
        <h2 className="label">Pull request</h2>
        {projectId && (
          <button
            type="button"
            className="button small quiet"
            onClick={() => showView({ kind: "prs", envKey, projectId })}
          >
            All PRs
          </button>
        )}
        {props.onClose && (
          <button
            type="button"
            className="icon-button"
            aria-label="Close pull request"
            onClick={props.onClose}
          >
            <CloseIcon size={16} />
          </button>
        )}
      </header>
      <CommentTargetContext value={conversationId}>
        <div className="diff-pane-body">
          {projectId === null && (
            <p className="panel-muted">This chat has no project, so it has no pull request.</p>
          )}
          {projectId !== null && target === null && (
            <p className="panel-muted">
              This chat has no pull request yet. Open one from the Session panel.
            </p>
          )}
          {projectId !== null && target !== null && (
            <PrDetailView
              key={target.number}
              projectId={projectId}
              number={target.number}
              head={target.head}
              envLabel={props.envLabel}
              online={online}
              conversationId={conversationId}
              onRebound={() => setPrTarget(conversationId, { number: target.number, head: null })}
            />
          )}
        </div>
      </CommentTargetContext>
    </aside>
  );
}
