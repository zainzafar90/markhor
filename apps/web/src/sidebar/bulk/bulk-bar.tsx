import { useState, type ReactElement } from "react";

import type { SidebarGroups } from "../../conversations/sidebar-groups.ts";
import { archiveConfirmSetting } from "../sidebar-confirm-settings.ts";
import {
  allGroupRows,
  bulkTargets,
  chatSelection,
  heldRows,
  selectionCount,
  useChatSelection,
} from "./chat-selection.ts";
import { useBulkChatActions } from "./use-bulk-chat-actions.ts";
import "./bulk-bar.css";

function plural(count: number): string {
  return count === 1 ? "1 chat" : `${count} chats`;
}

function countText(
  confirming: boolean,
  archiving: number,
  count: { found: number; missing: number },
): string {
  if (confirming) {
    return `Archive ${plural(archiving)}? Worktrees stay.`;
  }

  return count.missing > 0
    ? `${count.found} selected, ${count.missing} not loaded`
    : `${count.found} selected`;
}

export function BulkBar(props: { groups: SidebarGroups }): ReactElement | null {
  const held = useChatSelection();
  const actions = useBulkChatActions();
  const [confirming, setConfirming] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const rows = heldRows(allGroupRows(props.groups), held);
  const { found, missing } = selectionCount(rows, held);
  const archivable = bulkTargets(rows, "archive");

  if (held.size === 0) {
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
        {countText(confirming, archivable.length, { found, missing })}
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
