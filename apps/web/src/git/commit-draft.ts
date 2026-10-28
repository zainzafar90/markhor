import { useSyncExternalStore } from "react";

export type CommitDraft = { edited: string | null; unticked: readonly string[] };

const drafts = new Map<string, CommitDraft>();
const listeners = new Set<() => void>();

function subscribe(listener: () => void): () => void {
  listeners.add(listener);

  return () => listeners.delete(listener);
}

export function commitDraftKey(environment: string, conversation: string): string {
  return JSON.stringify([environment, conversation]);
}

export function commitDraftOf(key: string): CommitDraft | null {
  return drafts.get(key) ?? null;
}

export function setCommitDraft(key: string, draft: CommitDraft | null): void {
  if (draft === null) {
    drafts.delete(key);
  } else {
    drafts.set(key, draft);
  }

  listeners.forEach((listener) => listener());
}

export function useCommitDraft(
  environment: string,
  conversation: string,
): [CommitDraft | null, (draft: CommitDraft | null) => void] {
  const key = commitDraftKey(environment, conversation);
  const draft = useSyncExternalStore(subscribe, () => commitDraftOf(key));

  return [draft, (next) => setCommitDraft(key, next)];
}
