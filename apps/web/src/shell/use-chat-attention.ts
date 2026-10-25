import { useAttentionTitle } from "../approvals/approval-attention.ts";
import { useAttentionFavicon } from "./use-attention-favicon.ts";
import type { SidebarModel } from "./use-sidebar-model.ts";

/* title and favicon follow the chats */
export function useChatAttention(sidebar: SidebarModel): void {
  useAttentionTitle(sidebar.allChats);
  useAttentionFavicon(sidebar.needsYou);
}
