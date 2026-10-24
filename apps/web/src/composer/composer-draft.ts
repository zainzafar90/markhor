const PREFIX = "zenro.draft:";

export function readDraft(conversationId: string): string {
  try {
    return sessionStorage.getItem(PREFIX + conversationId) ?? "";
  } catch {
    return "";
  }
}

/* drafts are a convenience; storage failures are ignored */
export function writeDraft(conversationId: string, text: string): void {
  try {
    if (text === "") {
      sessionStorage.removeItem(PREFIX + conversationId);
    } else {
      sessionStorage.setItem(PREFIX + conversationId, text);
    }
  } catch {
    return;
  }
}
