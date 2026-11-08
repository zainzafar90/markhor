import type { MarkhorEvent } from "../contract/run/event-contract.ts";
import { openChatId, selectConversation } from "../conversations/use-selected-conversation.ts";
import { deviceStorage } from "../settings/device-storage.ts";
import { claimBanner } from "./banner-claim.ts";
import { browserPermission, readNotifyEnabled } from "./notify-setting.ts";
import { runNotice, type RunNotice } from "./run-notice.ts";

export function notifyRun(event: MarkhorEvent, titleOf: (id: string) => string | null): void {
  const allowed = browserPermission() === "granted" && readNotifyEnabled(deviceStorage());
  const notice = runNotice(event, {
    allowed,
    hidden: document.visibilityState !== "visible",
    openChat: openChatId(),
    title: event.conversation_id === null ? null : titleOf(event.conversation_id),
  });

  if (notice === null) {
    return;
  }

  const key = `${event.environment_id}:${event.journal_generation}:${event.seq}`;

  void claimBanner(key).then((mine) => {
    if (mine) {
      showBanner(notice, event.type);
    }
  });
}

function showBanner(notice: RunNotice, type: string): void {
  try {
    const shown = new Notification(notice.title, { body: notice.body, tag: notice.tag });

    shown.addEventListener("click", () => {
      window.focus();
      selectConversation(notice.conversationId);
      shown.close();
    });
  } catch (error) {
    /* phone browsers need a service worker */
    console.warn("markhor: notification not shown", { type, error });
  }
}
