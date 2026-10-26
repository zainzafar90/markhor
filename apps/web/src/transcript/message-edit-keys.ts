export type EditKeyAction = "cancel" | "send";

type KeyFacts = {
  key: string;
  metaKey: boolean;
  ctrlKey: boolean;
  shiftKey: boolean;
  isComposing: boolean;
};

/* plain enter is a new line; long messages need them */
export function editKeyAction(event: KeyFacts): EditKeyAction | null {
  if (event.isComposing) {
    return null;
  }

  if (event.key === "Escape") {
    return "cancel";
  }

  return event.key === "Enter" && (event.metaKey || event.ctrlKey) ? "send" : null;
}

export function editSendBlock(text: string): string | null {
  return text.trim() === "" ? "Write a message to send" : null;
}
