import { readDraft, writeDraft } from "./composer-draft.ts";

type Inserter = (snippet: string) => void;

/* the mounted composer per chat */
const inserters = new Map<string, Inserter>();

/* a space or newline keeps words apart */
export function withSnippet(text: string, snippet: string): string {
  if (text === "") {
    return snippet;
  }

  return /\s$/.test(text) ? `${text}${snippet}` : `${text} ${snippet}`;
}

export function registerInserter(conversationId: string, insert: Inserter): () => void {
  inserters.set(conversationId, insert);

  return () => {
    if (inserters.get(conversationId) === insert) {
      inserters.delete(conversationId);
    }
  };
}

/* no composer open: the draft keeps it */
export function insertIntoComposer(conversationId: string, snippet: string): void {
  const insert = inserters.get(conversationId);

  if (insert) {
    insert(snippet);
    return;
  }

  writeDraft(conversationId, withSnippet(readDraft(conversationId), snippet));
}
