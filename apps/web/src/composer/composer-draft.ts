export const DRAFT_PREFIX = "markhor.draft:";

/* per device: survives a tab close and restart */
export function readDraft(conversationId: string): string {
  try {
    return localStorage.getItem(DRAFT_PREFIX + conversationId) ?? "";
  } catch {
    return "";
  }
}

/* throws when storage fails, unlike the typing path */
export function readSavedDraft(conversationId: string): string {
  return localStorage.getItem(DRAFT_PREFIX + conversationId) ?? "";
}

export function persistDraft(conversationId: string, text: string): void {
  if (text === "") {
    localStorage.removeItem(DRAFT_PREFIX + conversationId);
  } else {
    localStorage.setItem(DRAFT_PREFIX + conversationId, text);
  }
}

/* one writer per chat across tabs; no locks: runs now */
export function withDraftLock<T>(conversationId: string, work: () => T): Promise<T> {
  if (typeof navigator === "undefined" || navigator.locks === undefined) {
    return new Promise((resolve) => resolve(work()));
  }

  return navigator.locks.request(DRAFT_PREFIX + conversationId, work);
}

/* only typing may ignore storage failures */
export function writeDraft(conversationId: string, text: string): void {
  void withDraftLock(conversationId, () => persistDraft(conversationId, text)).catch(
    () => undefined,
  );
}
