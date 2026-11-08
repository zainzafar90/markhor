import { persistDraft, readDraft, readSavedDraft, writeDraft } from "./composer-draft.ts";

type Inserter = (snippet: string) => void;
type Change = (text: string) => string;
type Updater = (change: Change) => void;

/* mounted composers per chat, for whole-text edits */
const updaters = new Map<string, Updater>();

export function registerUpdater(conversationId: string, update: Updater): () => void {
  updaters.set(conversationId, update);

  return () => {
    if (updaters.get(conversationId) === update) {
      updaters.delete(conversationId);
    }
  };
}

/* no composer: saved draft takes it; storage throws */
export function updateComposer(conversationId: string, change: Change): void {
  const update = updaters.get(conversationId);

  if (update) {
    update(change);
    return;
  }

  persistDraft(conversationId, change(readDraft(conversationId)));
}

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

export type StrictInsert = { kind: "inserted" } | { kind: "failed"; error: unknown };

/* saved draft first: a refusing storage inserts nothing */
export function insertSaved(conversationId: string, snippet: string): StrictInsert {
  try {
    persistDraft(conversationId, withSnippet(readSavedDraft(conversationId), snippet));
  } catch (error) {
    return { kind: "failed", error };
  }

  updaters.get(conversationId)?.((now) => withSnippet(now, snippet));

  return { kind: "inserted" };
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
