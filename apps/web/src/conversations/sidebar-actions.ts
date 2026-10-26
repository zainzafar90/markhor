import { createContext, useContext } from "react";

import type { ConversationMode } from "../contract/conversation-contract.ts";
import type { MarkChange } from "../contract/conversation-marks-contract.ts";
import type { ChatRow } from "./sidebar-chat-rows.ts";
import type { ProjectGroup } from "./sidebar-groups.ts";
import type { RenameTitle } from "./use-conversation-rename.ts";

/* what sidebar lines can ask the shell to do */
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
  setSettledOpen(section: string, open: boolean): void;
  newChat(group: ProjectGroup, mode: ConversationMode): void;
  openProjectSettings(group: ProjectGroup): void;
  importSession(group: ProjectGroup): void;
  openWorktrees(envKey: string, projectId: string | null): void;
  openUsage(envKey: string): void;
  openSchedule(envKey: string): void;
  openAgents(envKey: string): void;
  openCompare(envKey: string, groupId: string): void;
  openPrs(envKey: string, projectId: string): void;
  showMoreProjects(): void;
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
