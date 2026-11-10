import { useState, type ReactElement } from "react";

import { chatRowKey, type SidebarItem } from "../../conversations/sidebar-items.ts";
import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import { archiveConfirmSetting } from "../sidebar-confirm-settings.ts";
import { bulkTargets, chatSelection, useChatSelection } from "./chat-selection.ts";
import { useBulkChatActions } from "./use-bulk-chat-actions.ts";
import "../../styles/sidebar-bulk.css";

function selectedRows(items: readonly SidebarItem[], held: ReadonlySet<string>): ChatRow[] {
  const rows = items.flatMap((item) => (item.kind === "row" ? [item.row] : []));

  return rows.filter((row) => held.has(chatRowKey(row.envKey, row.id)));
}

function plural(count: number): string {
  return count === 1 ? "1 chat" : `${count} chats`;
}

export function BulkBar(props: { items: readonly SidebarItem[] }): ReactElement | null {
  const held = useChatSelection();
  const actions = useBulkChatActions();
  const [confirming, setConfirming] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const rows = selectedRows(props.items, held);
  const archivable = bulkTargets(rows, "archive");

  if (rows.length === 0) {
    return null;
  }

  async function run(work: Promise<number>, verb: string): Promise<void> {
    const failed = await work;

    setConfirming(false);
    setProblem(failed === 0 ? null : `${plural(failed)} could not be ${verb}.`);
  }

  function archive(): void {
    if (archiveConfirmSetting.get() === "ask" && !confirming) {
      setConfirming(true);

      return;
    }

    void run(actions.archive(archivable), "archived");
  }

  const pinnable = bulkTargets(rows, "pin");
  const unpinnable = bulkTargets(rows, "unpin");

  return (
    <div className="bulk-bar" role="toolbar" aria-label="Selected chats">
      <p className="bulk-count tabular" role="status">
        {confirming
          ? `Archive ${plural(archivable.length)}? Worktrees stay.`
          : `${rows.length} selected`}
      </p>
      {problem !== null && (
        <p className="form-error" role="alert">
          {problem}
        </p>
      )}
      <div className="bulk-actions">
        {!confirming && pinnable.length > 0 && (
          <button
            type="button"
            className="button small"
            onClick={() => void run(actions.pin(pinnable, true), "pinned")}
          >
            Pin
          </button>
        )}
        {!confirming && unpinnable.length > 0 && (
          <button
            type="button"
            className="button small"
            onClick={() => void run(actions.pin(unpinnable, false), "unpinned")}
          >
            Unpin
          </button>
        )}
        {archivable.length > 0 && (
          <button type="button" className="button small" onClick={archive}>
            Archive
          </button>
        )}
        <button
          type="button"
          className="button small"
          onClick={() => {
            if (confirming) {
              setConfirming(false);
            } else {
              chatSelection.clear();
            }
          }}
        >
          {confirming ? "Keep" : "Clear"}
        </button>
      </div>
    </div>
  );
}
