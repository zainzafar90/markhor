import type { StashList, StashSummary } from "../../contract/conversation/draft-stash-contract.ts";

/* the server refuses more; checked here to skip the trip */
export const STASH_MAX_BYTES = 1024 * 1024;

/* never overwrites: a blank line, then the stashed text */
export function restoredText(current: string, stashed: string): string {
  if (current.trim() === "") {
    return stashed;
  }

  return `${current.trimEnd()}\n\n${stashed}`;
}

/* null: the draft may be stashed */
export function stashRefusal(text: string): string | null {
  if (text.trim() === "") {
    return "Nothing to stash yet";
  }

  const bytes = new TextEncoder().encode(text).length;

  if (bytes > STASH_MAX_BYTES) {
    return `This draft is ${Math.ceil(bytes / 1024)} KiB; a stashed draft can be at most 1024 KiB`;
  }

  return null;
}

/* the entry a save would push out */
export function oldestIfFull(list: StashList | undefined): StashSummary | null {
  if (list === undefined || list.entries.length < list.limit) {
    return null;
  }

  return list.entries.at(-1) ?? null;
}

export function shortPreview(preview: string, length = 48): string {
  const line = preview.replaceAll(/\s+/g, " ").trim();

  return line.length > length ? `${line.slice(0, length - 1)}…` : line;
}

/* "3 min ago" style, for the list's hint */
export function savedAgo(savedAt: string, now: number): string {
  const seconds = Math.max(0, Math.round((now - Date.parse(savedAt)) / 1000));

  if (!Number.isFinite(seconds)) {
    return "";
  }

  if (seconds < 60) {
    return "just now";
  }

  if (seconds < 3600) {
    return `${Math.floor(seconds / 60)} min ago`;
  }

  if (seconds < 86_400) {
    return `${Math.floor(seconds / 3600)} h ago`;
  }

  return `${Math.floor(seconds / 86_400)} d ago`;
}
