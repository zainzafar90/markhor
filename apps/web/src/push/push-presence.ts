/* must equal OPEN_CHAT_MESSAGE in push-click-route.ts */
export const OPEN_CHAT_MESSAGE = "markhor.open-chat";

/* below the server's 75s presence expiry */
export const BEAT_MS = 30_000;

const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/;

export type LastBeat = { chat: string | null; at: number } | null;

/* hidden pages report away once, then stay quiet */
export function beatDue(last: LastBeat, chat: string | null, now: number): boolean {
  if (chat === null) {
    return last !== null && last.chat !== null;
  }

  return last === null || last.chat !== chat || now - last.at >= BEAT_MS;
}

export type PresenceBody = {
  subscription_id: string;
  conversation_id: string | null;
  window_id: string;
};

export function presenceBody(
  subscriptionId: string,
  chat: string | null,
  windowId: string,
): PresenceBody {
  return { subscription_id: subscriptionId, conversation_id: chat, window_id: windowId };
}

export function openChatRequest(data: unknown): string | null {
  if (typeof data !== "object" || data === null) {
    return null;
  }

  if (!("type" in data) || data.type !== OPEN_CHAT_MESSAGE || !("conversationId" in data)) {
    return null;
  }

  const id = data.conversationId;

  return typeof id === "string" && UUID.test(id) ? id : null;
}
