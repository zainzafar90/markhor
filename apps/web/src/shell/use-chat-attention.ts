import { useEffect, useRef, useSyncExternalStore } from "react";

import { useAttentionTitle } from "../approvals/approval-attention.ts";
import { seenTarget } from "../conversations/chat-marks.ts";
import { useChatMarks } from "../conversations/use-chat-marks.ts";
import { useAttentionFavicon } from "./use-attention-favicon.ts";
import type { SidebarModel } from "./use-sidebar-model.ts";

/* flicking through chats marks nothing */
const SEEN_DWELL_MS = 600;

function subscribeVisibility(listener: () => void): () => void {
  document.addEventListener("visibilitychange", listener);
  return () => document.removeEventListener("visibilitychange", listener);
}

function isVisible(): boolean {
  return document.visibilityState === "visible";
}

/* the open chat's output counts as seen on every device */
function useMarkSeen(sidebar: SidebarModel, openChat: string | null): void {
  const mark = useChatMarks();
  const visible = useSyncExternalStore(subscribeVisibility, isVisible);
  const found = openChat === null ? null : sidebar.index.chat(openChat);
  const target = found === null ? null : seenTarget(found.summary, visible);
  const envKey = found?.envKey ?? null;
  const tried = useRef<string | null>(null);

  useEffect(() => {
    if (target === null || envKey === null || openChat === null) {
      return;
    }

    const attempt = `${envKey}:${openChat}:${target}`;

    if (tried.current === attempt) {
      return;
    }

    const timer = window.setTimeout(() => {
      tried.current = attempt;
      mark(envKey, openChat, { mark: "seen", seq: target });
    }, SEEN_DWELL_MS);

    return () => window.clearTimeout(timer);
  }, [envKey, openChat, target, mark]);
}

/* title, favicon and seen marks follow the chats */
export function useChatAttention(sidebar: SidebarModel, openChat: string | null): void {
  useAttentionTitle(sidebar.allChats);
  useAttentionFavicon(sidebar.needsYou);
  useMarkSeen(sidebar, openChat);
}
