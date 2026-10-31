/* edits survive their row scrolling out of the virtual window */
const drafts = new Map<string, string>();

export function editDraftKey(conversationId: string, blockId: string): string {
  return `${conversationId}:${blockId}`;
}

export function readEditDraft(key: string): string | null {
  return drafts.get(key) ?? null;
}

export function writeEditDraft(key: string, text: string): void {
  drafts.set(key, text);
}

export function clearEditDraft(key: string): void {
  drafts.delete(key);
}
