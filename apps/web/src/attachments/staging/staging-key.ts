const SEPARATOR = "#edit:";

/* own tray: the composer's tiles stay apart */
export function editStagingKey(chat: string, blockId: string): string {
  return `${chat}${SEPARATOR}${blockId}`;
}

/* uploads belong to the chat itself */
export function chatOfStagingKey(key: string): string {
  const at = key.indexOf(SEPARATOR);

  return at < 0 ? key : key.slice(0, at);
}
