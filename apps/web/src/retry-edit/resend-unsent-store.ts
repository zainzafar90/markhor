export type UnsentStorage = {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem(key: string): void;
};

export type Unsent = { text: string; reason: string | null };

export type UnsentHold = { kind: "held" } | { kind: "unsaved"; message: string };

const PREFIX = "zenro.resend-unsent:";

/* text rewound out of a turn and not yet queued again */
export function createUnsentStore(storage: UnsentStorage) {
  const reasons = new Map<string, string>();
  const memory = new Map<string, string>();
  const cache = new Map<string, Unsent>();
  const listeners = new Map<string, Set<() => void>>();

  function read(conversationId: string): Unsent | null {
    let text: string | null = null;

    try {
      text = storage.getItem(PREFIX + conversationId);
    } catch (failure) {
      console.error("zenro: could not read unsent text", failure);
    }

    text ??= memory.get(conversationId) ?? null;

    if (text === null) {
      cache.delete(conversationId);
      return null;
    }

    const reason = reasons.get(conversationId) ?? null;
    const hit = cache.get(conversationId);

    if (hit && hit.text === text && hit.reason === reason) {
      return hit;
    }

    const next = { text, reason };

    cache.set(conversationId, next);
    return next;
  }

  function notify(conversationId: string): void {
    for (const listener of listeners.get(conversationId) ?? []) {
      listener();
    }
  }

  return {
    read,
    hold(conversationId: string, text: string): UnsentHold {
      reasons.delete(conversationId);
      memory.delete(conversationId);

      try {
        storage.setItem(PREFIX + conversationId, text);
      } catch (failure) {
        console.error("zenro: could not save unsent text", failure);
        memory.set(conversationId, text);
        notify(conversationId);

        return { kind: "unsaved", message: "This browser could not keep the text safe." };
      }

      notify(conversationId);
      return { kind: "held" };
    },
    fail(conversationId: string, reason: string): void {
      reasons.set(conversationId, reason);
      notify(conversationId);
    },
    clear(conversationId: string): void {
      reasons.delete(conversationId);
      memory.delete(conversationId);
      cache.delete(conversationId);

      try {
        storage.removeItem(PREFIX + conversationId);
      } catch (failure) {
        console.error("zenro: could not clear unsent text", failure);
      }

      notify(conversationId);
    },
    subscribe(conversationId: string, listener: () => void): () => void {
      const set = listeners.get(conversationId) ?? new Set();

      set.add(listener);
      listeners.set(conversationId, set);

      return () => {
        set.delete(listener);
      };
    },
  };
}

export type UnsentStore = ReturnType<typeof createUnsentStore>;
