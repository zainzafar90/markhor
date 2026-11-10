import { useCallback, useMemo, useState } from "react";

import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import { PROJECT_PAGE_LIMIT } from "../api/workspace-api.ts";
import { nestAgentChats } from "../conversations/sidebar-agent-children.ts";
import { sidebarGroups, type SidebarGroups } from "../conversations/sidebar-groups.ts";
import { itemChatIds, sidebarItems, type SidebarItem } from "../conversations/sidebar-items.ts";
import type { CreationState } from "../conversations/use-conversation-creator.ts";
import { foldGroupItems } from "../chat-group/chat-group-sidebar-items.ts";
import { useChatGroups } from "../chat-group/chat-group-queries.ts";
import { useNow } from "../conversations/use-now.ts";
import { useSidebarFolds, type FoldControls } from "../conversations/use-sidebar-folds.ts";
import { useProjectFilter, type ProjectFilterState } from "../conversations/project-filter.tsx";
import { regroupedItems } from "../sidebar/sidebar-regroup.ts";
import { orderByKeys, reorderKeys, rowCompare, type DropPlace } from "../sidebar/sidebar-sort.ts";
import { saveProjectOrder, useProjectOrder } from "../sidebar/sidebar-project-order.ts";
import { chatGroupingSetting, chatSortSetting } from "../sidebar/sidebar-view-settings.ts";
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
  showMoreProjects(): void;
  moveProject(key: string, target: string, place: DropPlace): void;
  needsYou: boolean;
};

export function useSidebarModel(creations: ReadonlyMap<string, CreationState>): SidebarModel {
  const now = useNow();
  const folds = useSidebarFolds();
  const filter = useProjectFilter();
  const [limit, setLimit] = useState(FIRST_PROJECTS);
  const pages = Math.max(1, Math.ceil(limit / PROJECT_PAGE_LIMIT));
  const index = useWorkspaceIndex(filter.query, pages);
  const projectLimit = filter.query === "" ? limit : pages * PROJECT_PAGE_LIMIT;
  const sort = chatSortSetting.use();
  const grouping = chatGroupingSetting.use();
  const projectOrder = useProjectOrder();
  const groups = useMemo(() => {
    /* other groupings list every loaded project's chats */
    const shown = grouping === "project" ? projectLimit : Number.MAX_SAFE_INTEGER;
    const built = sidebarGroups(index.envs, creations, now, shown, rowCompare(sort));

    return { ...built, projects: orderByKeys(built.projects, projectOrder) };
  }, [index.envs, creations, now, projectLimit, sort, grouping, projectOrder]);
  const chatGroups = useChatGroups();
  const items = useMemo(
    () =>
      nestAgentChats(
        foldGroupItems(
          grouping === "project"
            ? sidebarItems(groups, folds.folds)
            : regroupedItems(groups, folds.folds, grouping, now, rowCompare(sort)),
          chatGroups,
          folds.folds.settledOpen,
        ),
      ),
    [groups, folds.folds, chatGroups, grouping, sort, now],
  );
  const chatIds = useMemo(() => itemChatIds(items), [items]);
  const allChats = useMemo(() => index.envs.flatMap((env) => env.chats ?? []), [index.envs]);
  const showMoreProjects = useCallback(
    () => setLimit((current) => current + PROJECT_PAGE_LIMIT),
    [],
  );

  const moveProject = useCallback(
    (key: string, target: string, place: DropPlace) => {
      const keys = groups.projects.map((group) => group.key);

      if (!saveProjectOrder(reorderKeys(keys, key, target, place))) {
        console.warn("markhor: project order not saved");
      }
    },
    [groups.projects],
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
    showMoreProjects,
    moveProject,
    needsYou: allChats.some((item) => item.attention !== null),
  };
}
