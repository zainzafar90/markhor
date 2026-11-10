import { mentionInsert, type MentionEntry } from "./mention-index.ts";

export const MENTION_DRAG_TYPE = "application/x-markhor-mention";

const MAX_PATH = 1024;

/* absolute paths pass only under these */
const referenceRoots = new Set<string>();

export function allowReferenceRoot(root: string): void {
  referenceRoots.add(root.replace(/\/$/, ""));
}

function underReferenceRoot(bare: string): boolean {
  return [...referenceRoots].some((root) => bare.startsWith(`${root}/`));
}

/* relative or under a reference root; no traversal */
export function safeMentionPath(path: string): string | null {
  const bare = path.endsWith("/") ? path.slice(0, -1) : path;
  const absolute = bare.startsWith("/");

  if (bare === "" || path.length > MAX_PATH || /["\p{Cc}]/u.test(path)) {
    return null;
  }

  if (absolute && !underReferenceRoot(bare)) {
    return null;
  }

  const parts = (absolute ? bare.slice(1) : bare).split("/");

  return parts.some((part) => part === ".." || part === "." || part === "") ? null : path;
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
