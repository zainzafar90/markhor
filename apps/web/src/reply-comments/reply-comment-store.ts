import { isRecord } from "../contract/contract-reader.ts";
import {
  addComment,
  MAX_COMMENTS,
  type CommentSource,
  type ReplyComment,
  type TerminalSource,
} from "./reply-comment-format.ts";

export type TrayStorage = {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem(key: string): void;
};

type TrayAdd =
  | { kind: "added" }
  | { kind: "full"; message: string }
  | { kind: "unsaved"; message: string };

export const REPLY_COMMENTS_PREFIX = "markhor.reply-comments:";
const NONE: readonly ReplyComment[] = [];

function readSource(value: unknown): CommentSource | null {
  if (!isRecord(value)) {
    return null;
  }

  const { path, from, to } = value;

  return typeof path === "string" && typeof from === "number" && typeof to === "number"
    ? { path, from, to }
    : null;
}

function readTerminal(value: unknown): TerminalSource | null {
  if (!isRecord(value)) {
    return null;
  }

  const { label, from, to } = value;

  return typeof label === "string" && typeof from === "number" && typeof to === "number"
    ? { label, from, to }
    : null;
}

function readComment(value: unknown): ReplyComment | null {
  if (!isRecord(value)) {
    return null;
  }

  const { id, quote, comment } = value;

  if (typeof id !== "string" || typeof quote !== "string" || typeof comment !== "string") {
    return null;
  }

  const terminal = readTerminal(value["terminal"]);

  /* bad terminal field drops the row */
  if (value["terminal"] !== undefined && terminal === null) {
    return null;
  }

  return {
    id,
    quote,
    comment,
    source: readSource(value["source"]),
    ...(terminal && { terminal }),
  };
}

/* storage is untrusted: bad rows are dropped */
export function parseStored(raw: string | null): readonly ReplyComment[] {
  if (raw === null) {
    return NONE;
  }

  try {
    const value: unknown = JSON.parse(raw);

    if (!Array.isArray(value)) {
      return NONE;
    }

    return value
      .map(readComment)
      .filter((item) => item !== null)
      .slice(0, MAX_COMMENTS);
  } catch {
    return NONE;
  }
}

export type TrayLock = <T>(name: string, work: () => T) => Promise<T>;

/* no locks: still re-read before write */
export const browserLock: TrayLock = (name, work) => {
  if (typeof navigator === "undefined" || navigator.locks === undefined) {
    return new Promise((resolve) => resolve(work()));
  }

  return navigator.locks.request(name, work);
};

export function createTrayStore(storage: TrayStorage, lock: TrayLock = browserLock) {
  const cache = new Map<string, { raw: string | null; list: readonly ReplyComment[] }>();
  const listeners = new Map<string, Set<() => void>>();

  function read(conversationId: string): readonly ReplyComment[] {
    let raw: string | null = null;

    try {
      raw = storage.getItem(REPLY_COMMENTS_PREFIX + conversationId);
    } catch {
      return NONE;
    }

    const hit = cache.get(conversationId);

    if (hit && hit.raw === raw) {
      return hit.list;
    }

    const list = parseStored(raw);

    cache.set(conversationId, { raw, list });
    return list;
  }

  function notify(conversationId: string): void {
    for (const listener of listeners.get(conversationId) ?? []) {
      listener();
    }
  }

  function write(conversationId: string, list: readonly ReplyComment[]): void {
    if (list.length === 0) {
      storage.removeItem(REPLY_COMMENTS_PREFIX + conversationId);
    } else {
      storage.setItem(REPLY_COMMENTS_PREFIX + conversationId, JSON.stringify(list));
    }

    notify(conversationId);
  }

  return {
    read,
    add(conversationId: string, next: ReplyComment): Promise<TrayAdd> {
      return lock(REPLY_COMMENTS_PREFIX + conversationId, () => {
        const result = addComment(read(conversationId), next);

        if (result.kind === "full") {
          return result;
        }

        try {
          write(conversationId, result.list);
        } catch (failure) {
          console.error("markhor: could not save a reply comment", failure);
          return { kind: "unsaved", message: "This browser could not save the comment." } as const;
        }

        return { kind: "added" } as const;
      });
    },
    remove(conversationId: string, ...ids: string[]): Promise<void> {
      return lock(REPLY_COMMENTS_PREFIX + conversationId, () => {
        write(
          conversationId,
          read(conversationId).filter((item) => !ids.includes(item.id)),
        );
      });
    },
    clear(conversationId: string): Promise<void> {
      return lock(REPLY_COMMENTS_PREFIX + conversationId, () => write(conversationId, NONE));
    },
    subscribe(conversationId: string, listener: () => void): () => void {
      const set = listeners.get(conversationId) ?? new Set();

      set.add(listener);
      listeners.set(conversationId, set);

      return () => {
        set.delete(listener);
      };
    },
    /* another tab changed the key */
    changed(key: string | null): void {
      for (const conversationId of listeners.keys()) {
        if (key === null || key === REPLY_COMMENTS_PREFIX + conversationId) {
          notify(conversationId);
        }
      }
    },
  };
}
