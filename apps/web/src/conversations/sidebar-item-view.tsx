import type { ReactElement } from "react";

import { BranchIcon, CaretIcon } from "../art/icon.tsx";
import { ENV_STATUS_LABEL } from "../environments/environment-status.ts";
import { ConversationRow } from "./conversation-row.tsx";
import { ConversationRowSignal } from "./conversation-row-signal.tsx";
import { ProjectHeading } from "./project-heading.tsx";
import { useSidebarActions } from "./sidebar-actions.ts";
import type { ChatRow, WorktreeMark } from "./sidebar-groups.ts";
import type { SidebarItem } from "./sidebar-items.ts";
import { rowSignal } from "./sidebar-row-signal.ts";
import { PlusIcon } from "./sidebar-rail.tsx";

const WORKTREE_TITLE: Record<Exclude<WorktreeMark, null>, string> = {
  active: "Worktree",
  merged: "Worktree, merged",
  abandoned: "Worktree, kept",
  removed: "Worktree removed",
  unknown: "Worktree",
};

function RowLine(props: { row: ChatRow; nested: boolean }): ReactElement {
  const actions = useSidebarActions();
  const { row } = props;

  return (
    <ConversationRow
      id={row.id}
      title={row.title}
      current={row.id === actions.selected}
      onRename={row.known ? (title) => actions.rename(row.envKey, row.id, title) : null}
      onArchive={row.known ? () => actions.archive(row) : null}
      onSelect={() => actions.select(row.id)}
      onPreload={() => actions.preload(row)}
      onLeave={() => actions.leave(row)}
    >
      {row.worktree !== null && (
        <span
          className="row-worktree"
          data-state={row.worktree}
          title={WORKTREE_TITLE[row.worktree]}
        >
          <BranchIcon size={13} />
          <span className="visually-hidden">{WORKTREE_TITLE[row.worktree]}, </span>
        </span>
      )}
      <span className="conversation-title">{row.title}</span>
      <ConversationRowSignal signal={rowSignal(row)} now={actions.now} />
    </ConversationRow>
  );
}

function SettledLine(props: { section: string; count: number; open: boolean }): ReactElement {
  const actions = useSidebarActions();

  return (
    <button
      type="button"
      className="settled-toggle"
      aria-expanded={props.open}
      onClick={() => actions.setSettledOpen(props.section, !props.open)}
    >
      <span>
        Settled <span className="tabular">({props.count})</span>
      </span>
      <span className="settled-rule" aria-hidden="true" />
      <span className="settled-caret">
        <CaretIcon />
      </span>
    </button>
  );
}

function Heading(props: { section: "projects" | "chats"; count: number }): ReactElement {
  const actions = useSidebarActions();
  const count = <span className="sidebar-count tabular">{props.count}</span>;

  if (props.section === "chats") {
    return (
      <div className="sidebar-heading">
        <h2>Chats</h2>
        {count}
      </div>
    );
  }

  return (
    <div className="sidebar-heading">
      <h2>Projects</h2>
      {count}
      <button
        type="button"
        className="icon-button small"
        aria-label="Filter projects"
        title="Filter projects"
        onClick={actions.toggleProjectFilter}
      >
        <svg
          viewBox="0 0 24 24"
          width="14"
          height="14"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.8"
          aria-hidden="true"
        >
          <path d="M4 6h16M7 12h10M10 18h4" strokeLinecap="round" />
        </svg>
      </button>
      <button
        type="button"
        className="icon-button small"
        aria-label="New project"
        title="New project"
        onClick={actions.newProject}
      >
        <PlusIcon />
      </button>
    </div>
  );
}

export function SidebarItemView(props: { item: SidebarItem }): ReactElement {
  const actions = useSidebarActions();
  const { item } = props;

  switch (item.kind) {
    case "heading": {
      return <Heading section={item.section} count={item.count} />;
    }
    case "project": {
      return <ProjectHeading group={item.group} collapsed={item.collapsed} />;
    }
    case "row": {
      return <RowLine row={item.row} nested={item.nested} />;
    }
    case "settled": {
      return <SettledLine section={item.section} count={item.count} open={item.open} />;
    }
    case "more-projects": {
      return (
        <button type="button" className="sidebar-more" onClick={actions.showMoreProjects}>
          {item.hidden > 0 ? (
            <>
              Show more <span className="tabular">({item.hidden})</span>
            </>
          ) : (
            "Load more projects"
          )}
        </button>
      );
    }
    case "unreachable": {
      return (
        <p className="sidebar-offline" title={ENV_STATUS_LABEL[item.env.status]}>
          <span className="env-tag">{item.env.label}</span>
          {item.env.status === "unauthorized"
            ? "needs pairing again; its projects show once paired."
            : "is offline; its projects show when it's back."}
        </p>
      );
    }
    case "elsewhere": {
      return (
        <button
          type="button"
          className="settled-toggle"
          aria-expanded={!item.collapsed}
          onClick={() => actions.setCollapsed("elsewhere", !item.collapsed)}
        >
          <span>
            In older projects <span className="tabular">({item.count})</span>
          </span>
          <span className="settled-rule" aria-hidden="true" />
          <span className="settled-caret">
            <CaretIcon />
          </span>
        </button>
      );
    }
  }
}
