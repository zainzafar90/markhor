import { useEffect, useState } from "react";

import { useFolderListing } from "../../files/use-folder-files.ts";
import { type MentionEntry, type MentionRanked } from "./mention-index.ts";
import { cutNote, loadNote } from "./mention-notes.ts";
import { scheduleMentions } from "./mention-search.ts";

/* waiting: the popover fades in after 150 ms (CSS) */
export type MentionRows = {
  entries: readonly MentionEntry[];
  note: string | null;
  waiting: boolean;
};

const NONE: MentionRanked = { entries: [], more: false };

/* query null: no @ is open; the first @ fetches */
export function useMentionRows(
  conversationId: string,
  query: string | null,
  offline: boolean,
): MentionRows {
  const listing = useFolderListing(conversationId, query !== null);
  const files = listing.files;
  const [settled, setSettled] = useState<{
    files: readonly string[];
    query: string;
    found: MentionRanked;
  } | null>(null);

  useEffect(() => {
    if (query === null || files === null) {
      return;
    }

    return scheduleMentions(files, query, (found) => setSettled({ files, query, found }));
  }, [files, query]);

  const current = settled?.files === files && settled?.query === query;
  const found = current ? settled.found : NONE;

  if (query === null) {
    return { entries: [], note: null, waiting: false };
  }

  return {
    entries: found.entries,
    note: loadNote(listing.load, offline) ?? cutNote(listing.load, found, query),
    waiting: listing.load.kind === "loading" || (files !== null && !current),
  };
}
