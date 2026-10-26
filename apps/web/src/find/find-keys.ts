type FindKey = Pick<KeyboardEvent, "key" | "metaKey" | "ctrlKey" | "altKey" | "shiftKey">;

export function hasCommand(event: Pick<FindKey, "metaKey" | "ctrlKey">, mac: boolean): boolean {
  return mac ? event.metaKey && !event.ctrlKey : event.ctrlKey && !event.metaKey;
}

/* ⌘F on Mac, Ctrl+F elsewhere */
export function isFindKey(event: FindKey, mac: boolean): boolean {
  return (
    hasCommand(event, mac) && !event.altKey && !event.shiftKey && event.key.toLowerCase() === "f"
  );
}
