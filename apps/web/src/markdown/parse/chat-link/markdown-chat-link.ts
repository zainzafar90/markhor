const CHAT_ID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/;
const OTHER_VIEW = ["view", "env", "project", "group", "section"];

/* same app, same page, only ?c=<uuid>; else null */
export function chatLinkId(raw: string, page: string): string | null {
  const text = raw.trim();

  if (text === "" || !URL.canParse(text, page)) {
    return null;
  }

  const url = new URL(text, page);
  const here = new URL(page);

  if (!["http:", "https:"].includes(url.protocol) || url.origin !== here.origin) {
    return null;
  }

  if (url.pathname !== here.pathname || OTHER_VIEW.some((key) => url.searchParams.has(key))) {
    return null;
  }

  const id = url.searchParams.get("c");

  return id !== null && CHAT_ID.test(id) ? id : null;
}
