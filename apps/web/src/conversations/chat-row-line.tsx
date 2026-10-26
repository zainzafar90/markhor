import type { ReactElement } from "react";

import { BranchIcon } from "../art/icon.tsx";
import type { MarkChange } from "../contract/conversation-marks-contract.ts";
import type { MenuItem } from "../ui/menu.tsx";
import { snoozeUntil, type SnoozePreset } from "./chat-marks.ts";
import { ConversationRow } from "./conversation-row.tsx";
import { ConversationRowSignal } from "./conversation-row-signal.tsx";
import { exactTime, relativeTime } from "./relative-time.ts";
import { useSidebarActions } from "./sidebar-actions.ts";
import { rowMeta, type ChatRow, type WorktreeMark } from "./sidebar-chat-rows.ts";
import { agentChildHint } from "./sidebar-agent-children.ts";
import type { AgentChild } from "./sidebar-items.ts";
import { rowSignal } from "./sidebar-row-signal.ts";

const WORKTREE_TITLE: Record<Exclude<WorktreeMark, null>, string> = {
  active: "Worktree",
  merged: "Worktree, merged",
  abandoned: "Worktree, kept",
  removed: "Worktree removed",
  unknown: "Worktree",
};

const SNOOZE_LABEL: Record<SnoozePreset, string> = {
  hour: "Snooze for 1 hour",
  tomorrow: "Snooze until tomorrow",
  activity: "Snooze until new output",
};

function markItems(row: ChatRow, mark: (change: MarkChange) => void): MenuItem[] {
  if (!row.known) {
    return [];
  }

  const pinned = !row.pinned;
  const pin: MenuItem = {
    id: "pin",
    label: row.pinned ? "Unpin" : "Pin",
    run: () => mark({ mark: "pin", pinned }),
  };

  if (row.snoozed) {
    return [pin, { id: "wake", label: "Unsnooze", run: () => mark({ mark: "wake" }) }];
  }

  const presets: SnoozePreset[] = ["hour", "tomorrow", "activity"];

  return [
    pin,
    ...presets.map((preset) => ({
      id: `snooze-${preset}`,
      label: SNOOZE_LABEL[preset],
      run: () => mark({ mark: "snooze", until: snoozeUntil(preset, Date.now()) }),
    })),
  ];
}

function RowAge(props: { at: string | null; now: number }): ReactElement | null {
  const label = props.at === null ? null : relativeTime(props.at, props.now);

  if (props.at === null || label === null) {
    return null;
  }

  return (
    <time className="row-time tabular" dateTime={props.at} title={exactTime(props.at)}>
      {label}
    </time>
  );
}

function metaParts(row: ChatRow, nested: boolean, agentChild: AgentChild | undefined): string[] {
  const parts = rowMeta(row, !nested);

  return agentChild === undefined ? parts : [agentChildHint(agentChild.parentTitle), ...parts];
}

/* fixed two lines so the list never jumps */
export function ChatRowLine(props: {
  row: ChatRow;
  nested: boolean;
  agentChild?: AgentChild;
}): ReactElement {
  const actions = useSidebarActions();
  const { row } = props;
  const current = row.id === actions.selected;

  return (
    <ConversationRow
      id={row.id}
      title={row.title}
      current={current}
      onRename={row.known ? (title) => actions.rename(row.envKey, row.id, title) : null}
      onArchive={row.known ? () => actions.archive(row) : null}
      marks={markItems(row, (change) => actions.mark(row, change))}
      onSelect={() => actions.select(row.id)}
      onPreload={() => actions.preload(row)}
      onLeave={() => actions.leave(row)}
    >
      <span className="row-line">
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
        <ConversationRowSignal signal={rowSignal(row)} />
        {row.unread && !current && (
          <span className="row-unread" title="New output">
            <span className="visually-hidden">, new output</span>
          </span>
        )}
      </span>
      <span className="row-line row-meta">
        <span className="row-meta-text">
          {metaParts(row, props.nested, props.agentChild).join(" · ")}
        </span>
        <RowAge at={row.lastActivityAt} now={actions.now} />
      </span>
    </ConversationRow>
  );
}
