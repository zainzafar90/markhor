import { useMemo, useState } from "react";

import { useFolderListing, type FilesLoad } from "../../files/use-folder-files.ts";
import {
  mentionIndex,
  rankMentions,
  type MentionEntry,
  type MentionRanked,
} from "./mention-index.ts";

/* waiting: the popover fades in after 150 ms (CSS) */
export type MentionRows = {
  entries: readonly MentionEntry[];
  note: string | null;
  waiting: boolean;
};

const NONE: MentionRanked = { entries: [], more: false };

/* longer queries only narrow: an empty answer stays empty */
const emptyFor = new WeakMap<readonly MentionEntry[], string>();

function ranked(index: readonly MentionEntry[], query: string): MentionRanked {
  const empty = emptyFor.get(index);

  if (empty !== undefined && query.startsWith(empty)) {
    return NONE;
  }

  const found = rankMentions(index, query);

  if (found.entries.length === 0 && query.trim() !== "") {
    emptyFor.set(index, query);
  }

  return found;
}

function loadNote(load: FilesLoad, offline: boolean): string | null {
  if (load.kind === "loading") {
    return "Listing files…";
  }

  if (load.kind === "failed") {
    return offline ? "Offline: files can't be listed" : `Couldn't list files: ${load.message}`;
  }

  return null;
}

function cutNote(load: FilesLoad, found: MentionRanked, query: string): string | null {
  if (load.kind !== "ready") {
    return null;
  }

  if (found.entries.length === 0) {
    return /\s/.test(query) ? null : "No matching files";
  }

  if (load.truncated) {
    return `Searching the first ${load.count.toLocaleString()} files only`;
  }

  return found.more ? "More matches: keep typing" : null;
}

/* query null: no @ is open; the first @ fetches */
export function useMentionRows(
  conversationId: string,
  query: string | null,
  offline: boolean,
): MentionRows {
  const [asked, setAsked] = useState(false);

  if (query !== null && !asked) {
    setAsked(true);
  }

  const listing = useFolderListing(conversationId, asked);
  const index = useMemo(
    () => (listing.files ? mentionIndex(listing.files) : null),
    [listing.files],
  );
  const found = useMemo(
    () => (query === null || index === null ? NONE : ranked(index, query)),
    [index, query],
  );

  if (query === null) {
    return { entries: [], note: null, waiting: false };
  }

  return {
    entries: found.entries,
    note: loadNote(listing.load, offline) ?? cutNote(listing.load, found, query),
    waiting: listing.load.kind === "loading",
  };
}
