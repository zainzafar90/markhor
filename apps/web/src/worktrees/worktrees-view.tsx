import { useQuery } from "@tanstack/react-query";
import type { ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import { CRACKED_GARDEN, StateArt, ZEN_GARDEN } from "../art/state-art.tsx";
import { useNow } from "../conversations/use-now.ts";
import { sessionFor, useEnvironments } from "../environments/environments-context.tsx";
import { baseName } from "../projects/project-rules.ts";
import { PaneHeader } from "../shell/pane-header.tsx";
import { useRemoveWorktree } from "./use-remove-worktree.ts";
import { worktreesQuery } from "./use-worktrees.ts";
import { projectFolderOf, WorktreeItem } from "./worktree-item.tsx";

type ViewProps = {
  envKey: string;
  projectId: string | null;
  onOpenDrawer: (() => void) | null;
  onOpenChat(id: string): void;
};

function WorktreeList(props: ViewProps & { session: AppSession }): ReactElement {
  const { session, projectId } = props;
  const query = useQuery(worktreesQuery(session, projectId));
  const removal = useRemoveWorktree(session);
  const now = useNow();

  if (query.isPending) {
    return <p className="view-note">Asking git…</p>;
  }

  if (query.isError) {
    return (
      <StateArt art={CRACKED_GARDEN} className="view-state" role="alert">
        <p>Worktrees didn't load: {query.error.message}</p>
        <button type="button" className="button small" onClick={() => void query.refetch()}>
          Try again
        </button>
      </StateArt>
    );
  }

  const { worktrees, untracked } = query.data;

  return (
    <>
      {worktrees.length === 0 ? (
        <StateArt art={ZEN_GARDEN} title="No worktrees" className="view-state">
          <p>Worktree chats get one each; finished ones are cleaned up after merge.</p>
        </StateArt>
      ) : (
        <ul className="worktree-list">
          {worktrees.map((worktree) => (
            <WorktreeItem
              key={worktree.worktree_id}
              worktree={worktree}
              now={now}
              state={removal.states.get(worktree.worktree_id)}
              onRemove={() => removal.remove(worktree.worktree_id)}
              onOpenChat={() => props.onOpenChat(worktree.conversation_id)}
            />
          ))}
        </ul>
      )}
      <section className="untracked" aria-labelledby="untracked-title">
        <h2 id="untracked-title" className="view-subtitle">
          Untracked folders
        </h2>
        {projectId === null && (
          <p className="view-note">
            Untracked folders are checked per project. Open Worktrees from a project's menu.
          </p>
        )}
        {projectId !== null && untracked.length === 0 && (
          <p className="view-note">None. Every folder here is Zenro's.</p>
        )}
        {untracked.length > 0 && (
          <>
            <p className="view-note">Zenro didn't make these, so it never removes them.</p>
            <ul className="untracked-list">
              {untracked.map((folder) => (
                <li key={folder.path}>
                  <span className="panel-path">{folder.path}</span>
                  <span className="muted">
                    {folder.branch ?? "no branch"} ·{" "}
                    {baseName(projectFolderOf({ kind: "folder", path: folder.path }))}
                  </span>
                </li>
              ))}
            </ul>
          </>
        )}
      </section>
    </>
  );
}

export function WorktreesView(props: ViewProps): ReactElement {
  const environments = useEnvironments();
  const session = sessionFor(environments, props.envKey);
  const label = session?.environment.label ?? "unknown server";

  return (
    <>
      <PaneHeader title={`Worktrees · ${label}`} onOpenDrawer={props.onOpenDrawer} />
      <div className="view-body">
        {session ? (
          <WorktreeList {...props} session={session} />
        ) : (
          <p className="view-note" role="alert">
            That server isn't paired in this browser.
          </p>
        )}
      </div>
    </>
  );
}
