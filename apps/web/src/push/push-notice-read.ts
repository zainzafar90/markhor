/* worker-only: importing app modules would split the bundle */

export type PushNotice = { conversationId: string; title: string; body: string; tag: string };

const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/;
const MAX_TEXT = 200;

/* Safari revokes permission after silent pushes */
export const FALLBACK_NOTICE: PushNotice = {
  conversationId: "",
  title: "Markhor",
  body: "A chat needs a look",
  tag: "markhor",
};

function text(value: unknown): string | null {
  return typeof value === "string" && value.length > 0 && value.length <= MAX_TEXT ? value : null;
}

export function readChatId(value: unknown): string | null {
  return typeof value === "string" && UUID.test(value) ? value : null;
}

/* the server's PushNotice JSON, or null */
export function readPushNotice(value: unknown): PushNotice | null {
  if (typeof value !== "object" || value === null) {
    return null;
  }

  const conversationId = "conversation_id" in value ? readChatId(value.conversation_id) : null;
  const title = "title" in value ? text(value.title) : null;
  const body = "body" in value ? text(value.body) : null;
  const tag = "tag" in value ? text(value.tag) : null;

  if (conversationId === null || title === null || body === null || tag === null) {
    return null;
  }

  return { conversationId, title, body, tag };
}
