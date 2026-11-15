import { useState, useSyncExternalStore, type ReactElement } from "react";

import type { MarkChange } from "../contract/conversation/conversation-marks-contract.ts";
import type { MenuItem } from "../ui/menu.tsx";
import { useSyncSnapshot } from "../app/app-context.tsx";
import type { AcpAgent } from "../contract/agent/acp-agent-contract.ts";
import { BackgroundMark } from "../background/background-mark.tsx";
import { snoozeUntil, type SnoozePreset } from "./chat-marks.ts";
import { ConversationRow } from "./conversation-row.tsx";
import { ConversationRowSignal } from "./conversation-row-signal.tsx";
import { timestampSetting } from "../feel/feel-timestamp.ts";
import { exactTime, relativeTime } from "./relative-time.ts";
import { DeckMachineMark } from "../deck/machine/deck-machine-mark.tsx";
import { remoteMachine } from "../deck/machine/deck-machine-kind.ts";
import { useEnvironments } from "../environments/environments-context.tsx";
import { keptKey, useKeptChats } from "../sidebar/shelve/shelve-keep-store.ts";
import { keepMenuItem } from "../sidebar/shelve/shelve-menu.ts";
import { useSidebarActions } from "./sidebar-actions.ts";
import { rowMeta, type ChatRow, type WorktreeMark } from "./sidebar-chat-rows.ts";
import { agentChildHint } from "./sidebar-agent-children.ts";
import type { AgentChild } from "./sidebar-items.ts";
import { rowSignal } from "./sidebar-row-signal.ts";
import { STATUS_WORD } from "../status/chat-status.ts";
import { chatSelection, useChatSelection } from "../sidebar/bulk/chat-selection.ts";
import { chatRowKey } from "./sidebar-items.ts";
import { snoozePresetStore } from "./snooze/snooze-presets.ts";
import { SnoozeCustomDialog } from "./snooze/snooze-custom-dialog.tsx";
import { chatMoveItems } from "../sidebar/chat-order/chat-move-items.ts";
import { chatLinkItems } from "../composer/chat/chat-link-item.ts";
import { sideMenuItems } from "../shell/side-chat/side-chat-menu.ts";
import { useDrawerScope } from "../shell/use-shell-width.ts";
import { snoozeMenu, snoozeUntilNow, type SnoozeSpec } from "./snooze/snooze-spec.ts";

/* a live worktree is normal; stay quiet */
const WORKTREE_NOTE: Record<Exclude<WorktreeMark, null>, string | null> = {
  active: null,
  merged: "Worktree, merged",
  abandoned: "Worktree, kept",
  removed: "Worktree removed",
  unknown: null,
};

const SNOOZE_LABEL: Record<Exclude<SnoozePreset, "hour">, string> = {
  tomorrow: "Snooze until tomorrow",
  activity: "Snooze until new output",
};

function markItems(
  row: ChatRow,
  saved: readonly SnoozeSpec[],
  mark: (change: MarkChange) => void,
  askCustom: () => void,
): MenuItem[] {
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

  const presets = ["tomorrow", "activity"] as const;

  return [
    pin,
    ...snoozeMenu(saved, Date.now()).map((item) => ({
      id: `snooze-${item.id}`,
      label: item.label,
      run: () => mark({ mark: "snooze", until: snoozeUntilNow(saved, item, Date.now()) }),
    })),
    ...presets.map((preset) => ({
      id: `snooze-${preset}`,
      label: SNOOZE_LABEL[preset],
      run: () => mark({ mark: "snooze", until: snoozeUntil(preset, Date.now()) }),
    })),
    { id: "snooze-custom", label: "Snooze until…", run: askCustom },
  ];
}

function RowAge(props: { at: string | null; now: number }): ReactElement | null {
  const format = timestampSetting.use();
  const label = props.at === null ? null : relativeTime(props.at, props.now, format);

  if (props.at === null || label === null) {
    return null;
  }

  return (
    <time className="row-time tabular" dateTime={props.at} title={exactTime(props.at, format)}>
      {label}
    </time>
  );
}

function metaText(
  row: ChatRow,
  nested: boolean,
  agentChild: AgentChild | undefined,
  acpAgents: readonly AcpAgent[],
): string {
  const parts = rowMeta(row, !nested, acpAgents);
  const note = row.worktree === null ? null : WORKTREE_NOTE[row.worktree];
  const worktree = note === null ? [] : [note];
  const parent = agentChild === undefined ? [] : [agentChildHint(agentChild.parentTitle)];

  return [...parent, ...parts, ...worktree].join(" · ");
}

function RowSignal(props: { row: ChatRow; current: boolean }): ReactElement | null {
  const signal = rowSignal(props.row);

  if (signal.kind !== "none") {
    return <ConversationRowSignal signal={signal} />;
  }

  if (props.row.unread && !props.current) {
    return (
      <span className="row-word row-note row-note-unread" title="New output">
        New
      </span>
    );
  }

  return <span className="row-word row-note">{STATUS_WORD.idle}</span>;
}

export function ChatRowLine(props: {
  row: ChatRow;
  nested: boolean;
  agentChild?: AgentChild;
}): ReactElement {
  const actions = useSidebarActions();
  const presets = useSyncExternalStore(snoozePresetStore.subscribe, snoozePresetStore.get);
  const [customOpen, setCustomOpen] = useState(false);
  const held = useChatSelection();
  const kept = useKeptChats();
  const desktop = useDrawerScope() === null;
  const { row } = props;
  const current = row.id === actions.selected;
  const key = chatRowKey(row.envKey, row.id);
  const { environment } = useSyncSnapshot();
  const remote = remoteMachine(useEnvironments().sessions, row.envKey);
  const meta = metaText(row, props.nested, props.agentChild, environment?.acp_agents ?? []);

  return (
    <>
      <ConversationRow
        id={row.id}
        title={row.title}
        hint={meta}
        current={current}
        onRename={row.known ? (title) => actions.rename(row.envKey, row.id, title) : null}
        onArchive={row.known ? () => actions.archive(row) : null}
        marks={[
          ...sideMenuItems(row.id, actions.selected, desktop),
          ...chatLinkItems(row.id, row.title, actions.selected),
          ...chatMoveItems(row.id, actions),
          ...(row.known ? [keepMenuItem(row, kept.has(keptKey(row)))] : []),
          ...markItems(
            row,
            presets,
            (change) => actions.mark(row, change),
            () => setCustomOpen(true),
          ),
        ]}
        onSelect={() => actions.select(row.id)}
        onToggleSelect={row.known ? () => chatSelection.toggle(key) : null}
        selected={held.has(key)}
        selecting={held.size > 0}
        near={actions.chatMoves.get(row.id)}
        onMove={actions.moveChat}
        onPreload={() => actions.preload(row)}
        onLeave={() => actions.leave(row)}
      >
        <span className="row-line">
          <span className="conversation-title">{row.title}</span>
          {row.backgroundTasks !== undefined && row.status !== "running" && <BackgroundMark />}
          {held.has(key) && <span className="visually-hidden">, selected</span>}
          <RowSignal row={row} current={current} />
        </span>
        <span className="row-line row-meta">
          {remote !== null && <DeckMachineMark label={remote} />}
          <span className="row-meta-text">{meta}</span>
          <RowAge at={row.lastActivityAt} now={actions.now} />
        </span>
      </ConversationRow>
      {customOpen && (
        <SnoozeCustomDialog
          onPick={(until) => actions.mark(row, { mark: "snooze", until })}
          onClose={() => setCustomOpen(false)}
        />
      )}
    </>
  );
}
