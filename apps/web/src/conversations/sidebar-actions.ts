import { createContext, useContext } from "react";

import type { ConversationMode } from "../contract/conversation/conversation-contract.ts";
import type { MarkChange } from "../contract/conversation/conversation-marks-contract.ts";
import type { MainView } from "../shell/use-main-view.ts";
import type { ChatRow } from "./sidebar-chat-rows.ts";
import type { ProjectGroup } from "./sidebar-groups.ts";
import type { SectionActions } from "../sidebar/use-section-actions.ts";
import type { DropPlace } from "../sidebar/sidebar-sort.ts";
import type { ChatNeighbours } from "../sidebar/chat-order/sidebar-chat-order.ts";
import type { RenameTitle } from "./use-conversation-rename.ts";

export type SidebarActions = {
  selected: string | null;
  now: number;
  select(id: string): void;
  preload(row: ChatRow): void;
  leave(row: ChatRow): void;
  rename: RenameTitle;
  archive(row: ChatRow): void;
  mark(row: ChatRow, change: MarkChange): void;
  setCollapsed(key: string, collapsed: boolean): void;
  setShelvedOpen(section: string, open: boolean): void;
  newChat(group: ProjectGroup, mode: ConversationMode): void;
  openProjectSettings(group: ProjectGroup): void;
  /* deck lacks headings, so its menu names project */
  openProjectDialog(
    kind: "project-settings" | "new-worktree",
    envKey: string,
    projectId: string,
  ): void;
  importSession(group: ProjectGroup): void;
  openView(view: MainView): void;
  showMoreProjects(): void;
  moveProject(key: string, target: string, place: DropPlace): void;
  chatMoves: ReadonlyMap<string, ChatNeighbours>;
  moveChat(id: string, target: string, place: DropPlace): void;
  sections: SectionActions;
  newProject(): void;
  toggleProjectFilter(): void;
};

export const SidebarActionsContext = createContext<SidebarActions | null>(null);

export function useSidebarActions(): SidebarActions {
  const actions = useContext(SidebarActionsContext);

  if (!actions) {
    throw new Error("useSidebarActions needs a SidebarActionsContext provider");
  }

  return actions;
}
