const PREFIX = "zenro.draft:";

/* per device: survives a tab close and restart */
export function readDraft(conversationId: string): string {
  try {
    return localStorage.getItem(PREFIX + conversationId) ?? "";
  } catch {
    return "";
  }
}

/* drafts are a convenience; storage failures are ignored */
export function writeDraft(conversationId: string, text: string): void {
  try {
    if (text === "") {
      localStorage.removeItem(PREFIX + conversationId);
    } else {
      localStorage.setItem(PREFIX + conversationId, text);
    }
  } catch {
    return;
  }
}
