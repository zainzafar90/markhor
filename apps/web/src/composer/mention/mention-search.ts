import {
  mentionIndex,
  rankMentions,
  type MentionEntry,
  type MentionRanked,
} from "./mention-index.ts";

const indexes = new WeakMap<readonly string[], readonly MentionEntry[]>();

export function scheduleMentions(
  files: readonly string[],
  query: string,
  receive: (found: MentionRanked) => void,
): () => void {
  const timer = setTimeout(() => {
    const index = indexes.get(files) ?? mentionIndex(files);

    indexes.set(files, index);
    receive(rankMentions(index, query));
  }, 100);

  return () => clearTimeout(timer);
}
