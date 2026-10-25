type FindKey = Pick<KeyboardEvent, "key" | "metaKey" | "ctrlKey" | "altKey" | "shiftKey">;

/* ⌘F on Mac, Ctrl+F elsewhere */
export function isFindKey(event: FindKey, mac: boolean): boolean {
  const command = mac ? event.metaKey && !event.ctrlKey : event.ctrlKey && !event.metaKey;

  return command && !event.altKey && !event.shiftKey && event.key.toLowerCase() === "f";
}
