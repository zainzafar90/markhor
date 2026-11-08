type Listener = (query: string) => void;

const pending = new Map<string, string>();
const watchers = new Map<string, Set<Listener>>();

/* held until the chat's find mounts */
export function queueFindQuery(conversationId: string, query: string): void {
  if (query.trim() === "") {
    return;
  }

  const live = watchers.get(conversationId);

  if (live === undefined || live.size === 0) {
    pending.set(conversationId, query);
    return;
  }

  for (const listener of live) {
    listener(query);
  }
}

export function watchFindQuery(conversationId: string, listener: Listener): () => void {
  const held = pending.get(conversationId);

  if (held !== undefined) {
    pending.delete(conversationId);
    listener(held);
  }

  const live = watchers.get(conversationId) ?? new Set<Listener>();

  live.add(listener);
  watchers.set(conversationId, live);

  return () => {
    live.delete(listener);
  };
}
