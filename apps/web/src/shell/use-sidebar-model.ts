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
import { saveSections, useSections } from "../sidebar/sidebar-section-store.ts";
import { assignProject, sectionOf } from "../sidebar/sidebar-sections.ts";
import { useSectionActions, type SectionActions } from "../sidebar/use-section-actions.ts";
import {
  chatRuns,
  chatScopes,
  neighbourMap,
  rankedIds,
  withChatOrder,
  type ChatNeighbours,
} from "../sidebar/chat-order/sidebar-chat-order.ts";
import { announceChatMove, moveAnnouncement } from "../sidebar/chat-order/chat-move-announce.ts";
import { useChatMarks } from "../conversations/use-chat-marks.ts";
import { saveProjectOrder, useProjectOrder } from "../sidebar/sidebar-project-order.ts";
import { pinnedFirst, useProjectPins } from "../sidebar/pins/sidebar-project-pins.ts";
import { chatGroupingSetting, chatSortSetting } from "../sidebar/sidebar-view-settings.ts";
import { useShelfSync } from "../sidebar/shelve/use-shelf-sync.ts";
import { useShelveRule } from "../sidebar/shelve/use-shelve-rule.ts";
import { withWorkingShelf, workingShelfSetting } from "../sidebar/shelf/working-shelf.ts";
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
  chatMoves: ReadonlyMap<string, ChatNeighbours>;
  moveChat(id: string, target: string, place: DropPlace): void;
  sections: SectionActions;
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
  const shelveRule = useShelveRule();

  useShelfSync(index.envs);

  const sort = chatSortSetting.use();
  const grouping = chatGroupingSetting.use();
  const projectOrder = useProjectOrder();
  const marker = useChatMarks();
  const allChats = useMemo(() => index.envs.flatMap((env) => env.chats ?? []), [index.envs]);
  const chatOrder = useMemo(() => rankedIds(allChats), [allChats]);
  const compare = useMemo(() => withChatOrder(rowCompare(sort), chatOrder), [sort, chatOrder]);
  const projectPins = useProjectPins();
  const shelf = workingShelfSetting.use() === "on" && grouping !== "status";
  const sections = useSections();
  const sectionActions = useSectionActions(sections);
  const groups = useMemo(() => {
    /* other groupings list every loaded project's chats */
    const shown = grouping === "project" ? projectLimit : Number.MAX_SAFE_INTEGER;
    const built = sidebarGroups(
      index.envs,
      creations,
      now,
      shown,
      compare,
      projectPins,
      shelveRule,
    );

    return {
      ...built,
      projects: pinnedFirst(orderByKeys(built.projects, projectOrder), projectPins),
    };
  }, [
    index.envs,
    creations,
    now,
    projectLimit,
    compare,
    grouping,
    projectOrder,
    projectPins,
    shelveRule,
  ]);
  const chatGroups = useChatGroups();
  const items = useMemo(() => {
    const build = (view: SidebarGroups): SidebarItem[] =>
      grouping === "project"
        ? sidebarItems(view, folds.folds, sections)
        : regroupedItems(view, folds.folds, grouping, now, compare, shelveRule);
    const base = shelf ? withWorkingShelf(groups, folds.folds, compare, build) : build(groups);

    return nestAgentChats(foldGroupItems(base, chatGroups, folds.folds.shelvedOpen));
  }, [groups, folds.folds, chatGroups, grouping, compare, now, sections, shelf, shelveRule]);
  const chatIds = useMemo(() => itemChatIds(items), [items]);
  const runs = useMemo(() => chatRuns(items), [items]);
  const chatMoves = useMemo(() => neighbourMap(runs, chatScopes(items)), [runs, items]);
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

      /* dropping beside a project joins its section */
      const home = sectionOf(sections, target);

      if (home !== sectionOf(sections, key) && !saveSections(assignProject(sections, key, home))) {
        console.warn("markhor: sidebar sections not saved");
      }
    },
    [groups.projects, sections],
  );

  const moveChat = useCallback(
    (id: string, target: string, place: DropPlace) => {
      const scope = chatMoves.get(id)?.scope;
      const home = index.chat(id);

      /* other project or server: the server would refuse */
      if (home === null || scope === undefined || scope !== chatMoves.get(target)?.scope) {
        return;
      }

      const shown = chatIds.filter((chat) => chatMoves.get(chat)?.scope === scope);

      void marker(home.envKey, id, { mark: "move", target, place }).then((saved) => {
        if (saved) {
          announceChatMove(
            moveAnnouncement(home.summary.title ?? "chat", shown, id, target, place),
          );
        }
      });
    },
    [chatMoves, chatIds, index, marker],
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
    chatMoves,
    moveChat,
    sections: sectionActions,
    needsYou: allChats.some((item) => item.attention !== null),
  };
}
