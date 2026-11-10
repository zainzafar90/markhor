import type { ReactElement } from "react";

import { CaretIcon } from "../art/icon.tsx";
import { ENV_STATUS_LABEL } from "../environments/environment-status.ts";
import { ChatGroupRow } from "../chat-group/chat-group-row.tsx";
import { ChatRowLine } from "./chat-row-line.tsx";
import { SectionHeading } from "./sections/section-heading.tsx";
import { ProjectHeading } from "./project-heading.tsx";
import { useSidebarActions } from "./sidebar-actions.ts";
import { foldKey, type FoldKind, type HeadingSection, type SidebarItem } from "./sidebar-items.ts";
import { PlusIcon } from "./sidebar-rail.tsx";

const FOLD_LABEL: Record<FoldKind, string> = { settled: "Settled", snoozed: "Snoozed" };

function FoldLine(props: {
  kind: FoldKind;
  section: string;
  count: number;
  open: boolean;
}): ReactElement {
  const actions = useSidebarActions();

  return (
    <button
      type="button"
      className="settled-toggle"
      aria-expanded={props.open}
      onClick={() => actions.setSettledOpen(foldKey(props.kind, props.section), !props.open)}
    >
      <span>
        {FOLD_LABEL[props.kind]} <span className="tabular">({props.count})</span>
      </span>
      <span className="settled-rule" aria-hidden="true" />
      <span className="settled-caret">
        <CaretIcon />
      </span>
    </button>
  );
}

const HEADING_LABEL: Record<Exclude<HeadingSection, "projects">, string> = {
  pinned: "Pinned",
  chats: "Chats",
  "needs-you": "Needs you",
  running: "Running",
  idle: "Idle",
};

function Heading(props: { section: HeadingSection }): ReactElement {
  const actions = useSidebarActions();

  if (props.section !== "projects") {
    return (
      <div className="sidebar-heading">
        <h2>{HEADING_LABEL[props.section]}</h2>
      </div>
    );
  }

  return (
    <div className="sidebar-heading">
      <h2>Projects</h2>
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
        aria-label="New section"
        title="New section"
        onClick={actions.sections.create}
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
          <path d="M4 7h16M4 12h10M4 17h6" strokeLinecap="round" />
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
      return <Heading section={item.section} />;
    }
    case "project": {
      return (
        <ProjectHeading
          group={item.group}
          collapsed={item.collapsed}
          move={item.move}
          inSection={item.inSection}
        />
      );
    }
    case "section": {
      return <SectionHeading item={item} />;
    }
    case "row": {
      return <ChatRowLine row={item.row} nested={item.nested} agentChild={item.agentChild} />;
    }
    case "group": {
      return <ChatGroupRow item={item} />;
    }
    case "settled":
    case "snoozed": {
      return (
        <FoldLine kind={item.kind} section={item.section} count={item.count} open={item.open} />
      );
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
