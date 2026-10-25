import type { ZenroEvent } from "../contract/event-contract.ts";
import { openChatId, selectConversation } from "../conversations/use-selected-conversation.ts";
import { deviceStorage } from "../markdown/code-run-setting.ts";
import { browserPermission, readNotifyEnabled } from "./notify-setting.ts";
import { runNotice } from "./run-notice.ts";

/* desktop banner for a run that needs a look */
export function notifyRun(event: ZenroEvent, titleOf: (id: string) => string | null): void {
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

  try {
    const shown = new Notification(notice.title, { body: notice.body, tag: notice.tag });

    shown.addEventListener("click", () => {
      window.focus();
      selectConversation(notice.conversationId);
      shown.close();
    });
  } catch (error) {
    /* phone browsers need a service worker */
    console.warn("zenro: notification not shown", { type: event.type, error });
  }
}
