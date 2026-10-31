import type { MarkhorEvent } from "../contract/run/event-contract.ts";

/* allowed: switched on and permitted by the browser */
export type NoticeContext = {
  allowed: boolean;
  hidden: boolean;
  openChat: string | null;
  title: string | null;
};

export type RunNotice = { conversationId: string; tag: string; title: string; body: string };

/* no error text: banners show on lock screens */
function noticeBody(event: MarkhorEvent): string | null {
  switch (event.type) {
    case "run.ended": {
      if (event.data.status === "interrupted") {
        return null;
      }

      return event.data.status === "completed" ? "Finished" : "Failed";
    }
    case "run.approval_requested": {
      return `Needs approval: ${event.data.tool_name}`;
    }
    case "run.question_asked": {
      return "Needs an answer";
    }
    case "run.dispatch_unknown": {
      return "Needs attention";
    }
    default: {
      return null;
    }
  }
}

/* one banner per chat; a newer one replaces it */
export function runNotice(event: MarkhorEvent, context: NoticeContext): RunNotice | null {
  const conversationId = event.conversation_id;

  if (!context.allowed || conversationId === null) {
    return null;
  }

  if (!context.hidden && context.openChat === conversationId) {
    return null;
  }

  const body = noticeBody(event);

  if (body === null) {
    return null;
  }

  return { conversationId, tag: `markhor:${conversationId}`, title: context.title ?? "Chat", body };
}
