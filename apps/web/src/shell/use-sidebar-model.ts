import { useMemo, useState } from "react";

import type { ConversationSummary } from "../contract/conversation-contract.ts";
import type { SidebarMode } from "../conversations/sidebar-rail.tsx";
import {
  sidebarRows,
  sidebarSections,
  visibleChatIds,
  type SidebarSections,
} from "../conversations/sidebar-rows.ts";
import type { CreationState } from "../conversations/use-conversation-creator.ts";
import { useNow } from "../conversations/use-now.ts";
import { useSettledFold } from "../conversations/use-settled-fold.ts";

export type SidebarModel = {
  now: number;
  sections: SidebarSections;
  chatIds: string[];
  settledOpen: boolean;
  setSettledOpen(open: boolean): void;
  mode: SidebarMode;
  setMode(mode: SidebarMode): void;
  needsYou: boolean;
};

const NO_CHATS: readonly ConversationSummary[] = [];

export function useSidebarModel(
  loaded: readonly ConversationSummary[] | undefined,
  creations: ReadonlyMap<string, CreationState>,
): SidebarModel {
  const list = loaded ?? NO_CHATS;
  const now = useNow();
  const [settledOpen, setSettledOpen] = useSettledFold();
  const [mode, setMode] = useState<SidebarMode>("chats");
  const sections = useMemo(
    () => sidebarSections(sidebarRows(list, creations), now),
    [list, creations, now],
  );
  const chatIds = useMemo(() => visibleChatIds(sections, settledOpen), [sections, settledOpen]);

  return {
    now,
    sections,
    chatIds,
    settledOpen,
    setSettledOpen,
    mode,
    setMode,
    needsYou: list.some((item) => item.attention !== null),
  };
}
