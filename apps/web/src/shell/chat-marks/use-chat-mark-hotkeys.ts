import { envRows } from "../../conversations/new-chat-project.ts";
import type { SidebarActions } from "../../conversations/sidebar-actions.ts";
import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import { useActionHotkey } from "../../shortcuts/use-action-hotkey.ts";
import type { SidebarModel } from "../use-sidebar-model.ts";

/* chats still being created have no marks */
export function selectedKnownRow(
  rows: readonly ChatRow[],
  selected: string | null,
): ChatRow | null {
  return rows.find((row) => row.id === selected && row.known) ?? null;
}

export function useChatMarkHotkeys(actions: SidebarActions, sidebar: SidebarModel): void {
  const row = selectedKnownRow(envRows(sidebar.index.envs, sidebar.now), actions.selected);

  useActionHotkey(
    "chat.pin",
    row === null ? null : () => actions.mark(row, { mark: "pin", pinned: !row.pinned }),
  );
  useActionHotkey("chat.archive", row === null ? null : () => actions.archive(row));
}
