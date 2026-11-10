import { mentionInsert, type MentionEntry } from "./mention-index.ts";

export const MENTION_DRAG_TYPE = "application/x-markhor-mention";

const MAX_PATH = 1024;

/* relative, no traversal, no control characters */
export function safeMentionPath(path: string): string | null {
  const bare = path.endsWith("/") ? path.slice(0, -1) : path;

  if (bare === "" || path.length > MAX_PATH || bare.startsWith("/") || /["\p{Cc}]/u.test(path)) {
    return null;
  }

  return bare.split("/").some((part) => part === ".." || part === "." || part === "") ? null : path;
}

export function writeMentionDrag(data: DataTransfer, path: string, kind: "file" | "dir"): void {
  data.effectAllowed = "copy";
  data.setData(MENTION_DRAG_TYPE, kind === "dir" ? `${path}/` : path);
}

export function carriesMention(data: DataTransfer | null): boolean {
  return data !== null && [...data.types].includes(MENTION_DRAG_TYPE);
}

export function mentionSnippet(data: DataTransfer | null): string | null {
  const raw = data?.getData(MENTION_DRAG_TYPE) ?? "";
  const path = safeMentionPath(raw);

  if (path === null) {
    return null;
  }

  const entry: MentionEntry = { path, lower: "", nameAt: 0, folder: path.endsWith("/") };

  return `${mentionInsert(entry).trimEnd()} `;
}
