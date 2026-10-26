import { useCallback, useMemo, useState } from "react";

import type { ConversationSummary } from "../contract/conversation-contract.ts";
import { PROJECT_PAGE_LIMIT } from "../api/workspace-api.ts";
import { nestAgentChats } from "../conversations/sidebar-agent-children.ts";
import { sidebarGroups, type SidebarGroups } from "../conversations/sidebar-groups.ts";
import { itemChatIds, sidebarItems, type SidebarItem } from "../conversations/sidebar-items.ts";
import type { SidebarMode } from "../conversations/sidebar-rail.tsx";
import type { CreationState } from "../conversations/use-conversation-creator.ts";
import { foldGroupItems } from "../fan-out/fan-out-sidebar-items.ts";
import { useChatGroups } from "../fan-out/fan-out-queries.ts";
import { useNow } from "../conversations/use-now.ts";
import { useSidebarFolds, type FoldControls } from "../conversations/use-sidebar-folds.ts";
import { useProjectFilter, type ProjectFilterState } from "../conversations/project-filter.tsx";
import { useWorkspaceIndex, type WorkspaceIndex } from "./use-workspace-index.ts";

const FIRST_PROJECTS = 10;

export type SidebarModel = {
  now: number;
  index: WorkspaceIndex;
  groups: SidebarGroups;
  items: SidebarItem[];
  chatIds: string[];
  allChats: ConversationSummary[];
  folds: FoldControls;
  filter: ProjectFilterState;
  mode: SidebarMode;
  setMode(mode: SidebarMode): void;
  showMoreProjects(): void;
  needsYou: boolean;
};

export function useSidebarModel(creations: ReadonlyMap<string, CreationState>): SidebarModel {
  const now = useNow();
  const folds = useSidebarFolds();
  const filter = useProjectFilter();
  const [mode, setMode] = useState<SidebarMode>("chats");
  const [limit, setLimit] = useState(FIRST_PROJECTS);
  const pages = Math.max(1, Math.ceil(limit / PROJECT_PAGE_LIMIT));
  const index = useWorkspaceIndex(filter.query, pages);
  const groups = useMemo(
    () =>
      sidebarGroups(
        index.envs,
        creations,
        now,
        filter.query === "" ? limit : pages * PROJECT_PAGE_LIMIT,
      ),
    [index.envs, creations, now, limit, pages, filter.query],
  );
  const chatGroups = useChatGroups();
  const items = useMemo(
    () =>
      nestAgentChats(
        foldGroupItems(sidebarItems(groups, folds.folds), chatGroups, folds.folds.settledOpen),
      ),
    [groups, folds.folds, chatGroups],
  );
  const chatIds = useMemo(() => itemChatIds(items), [items]);
  const allChats = useMemo(() => index.envs.flatMap((env) => env.chats ?? []), [index.envs]);
  const showMoreProjects = useCallback(
    () => setLimit((current) => current + PROJECT_PAGE_LIMIT),
    [],
  );

  return {
    now,
    index,
    groups,
    items,
    chatIds,
    allChats,
    folds,
    filter,
    mode,
    setMode,
    showMoreProjects,
    needsYou: allChats.some((item) => item.attention !== null),
  };
}
