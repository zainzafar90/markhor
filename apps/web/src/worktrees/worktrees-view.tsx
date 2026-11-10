import { useQuery } from "@tanstack/react-query";
import { useMemo, useState, type ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import { CRACKED_GARDEN, StateArt, ZEN_GARDEN } from "../art/state-art.tsx";
import { conversationsQuery } from "../conversations/use-conversations.ts";
import { useNow } from "../conversations/use-now.ts";
import { sessionFor, useEnvironments } from "../environments/environments-context.tsx";
import { baseName } from "../projects/project-rules.ts";
import { projectsQuery } from "../projects/use-projects.ts";
import { scheduleListQuery } from "../schedule/schedule-queries.ts";
import { PaneHeader } from "../shell/pane-header.tsx";
import { CleanupDialog } from "./cleanup/worktree-cleanup-dialog.tsx";
import { worktreesQuery } from "./use-worktrees.ts";
import { worktreeSettingsQuery } from "./worktree-queries.ts";
import { activityByChat, heldChats } from "./cleanup/worktree-held.ts";
import { projectFolderOf, WorktreeItem } from "./worktree-item.tsx";
import { groupWorktrees } from "./group/worktree-groups.ts";
import { sortWorktrees, type WorktreeSort } from "./worktree-sort.ts";
import { WorktreesToolbar } from "./worktrees-toolbar.tsx";

type ViewProps = {
  envKey: string;
  projectId: string | null;
  onOpenDrawer: (() => void) | null;
  onOpenChat(id: string): void;
  onOpenSettings(): void;
};

function Untracked(props: {
  projectId: string | null;
  untracked: readonly { path: string; branch: string | null }[];
}): ReactElement {
  const { projectId, untracked } = props;

  return (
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
        <p className="view-note">None. Every folder here is Markhor's.</p>
      )}
      {untracked.length > 0 && (
        <>
          <p className="view-note">Markhor didn't make these, so it never removes them.</p>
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
  );
}

function WorktreeList(props: ViewProps & { session: AppSession }): ReactElement {
  const { session, projectId } = props;
  const query = useQuery(worktreesQuery(session, projectId));
  const chats = useQuery(conversationsQuery(session));
  const settings = useQuery(worktreeSettingsQuery(session));
  const schedule = useQuery(scheduleListQuery(session, "passive"));
  const projects = useQuery({ ...projectsQuery(session, "", 1), enabled: projectId === null });
  const [sort, setSort] = useState<WorktreeSort>("newest");
  const [cleaning, setCleaning] = useState(false);
  const now = useNow();
  const activity = useMemo(
    () => activityByChat(chats.data ?? [], heldChats(schedule.data?.tasks ?? []), now),
    [chats.data, schedule.data, now],
  );
  const shown = useMemo(() => sortWorktrees(query.data?.worktrees ?? [], sort), [query.data, sort]);

  const groups = useMemo(() => {
    const names = new Map((projects.data?.projects ?? []).map((p) => [p.project_id, p.name]));

    return groupWorktrees(shown, (id) => names.get(id) ?? "Unknown project");
  }, [shown, projects.data]);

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

  return (
    <>
      <WorktreesToolbar
        worktrees={shown}
        sort={sort}
        onSort={setSort}
        onCleanup={() => setCleaning(true)}
        onOpenSettings={props.onOpenSettings}
      />
      {shown.length === 0 ? (
        <StateArt art={ZEN_GARDEN} title="No worktrees" className="view-state">
          <p>Worktree chats get one each; finished ones are cleaned up after merge.</p>
        </StateArt>
      ) : (
        groups.map((group) => (
          <section key={group.projectId} aria-label={projectId === null ? group.title : undefined}>
            {projectId === null && <h2 className="view-subtitle">{group.title}</h2>}
            <ul className="worktree-list">
              {group.worktrees.map((worktree) => (
                <WorktreeItem
                  key={worktree.worktree_id}
                  session={session}
                  worktree={worktree}
                  now={now}
                  lastActivity={activity.get(worktree.conversation_id) ?? null}
                  idleDays={settings.data?.idle_days ?? null}
                  onOpenChat={() => props.onOpenChat(worktree.conversation_id)}
                />
              ))}
            </ul>
          </section>
        ))
      )}
      <Untracked projectId={projectId} untracked={query.data.untracked} />
      {cleaning && (
        <CleanupDialog session={session} projectId={projectId} onClose={() => setCleaning(false)} />
      )}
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
