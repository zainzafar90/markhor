/* tile ids per chat, in the order they were added */
export function createTileOrder() {
  const order = new Map<string, string[]>();

  function ids(chat: string): readonly string[] {
    return order.get(chat) ?? [];
  }

  return {
    ids,
    has: (chat: string, id: string): boolean => ids(chat).includes(id),
    started: (chat: string): boolean => order.has(chat),
    start(chat: string): void {
      order.set(chat, []);
    },
    add(chat: string, id: string): void {
      order.set(chat, [...ids(chat), id]);
    },
    without(chat: string, gone: readonly string[]): void {
      order.set(
        chat,
        ids(chat).filter((id) => !gone.includes(id)),
      );
    },
  };
}
