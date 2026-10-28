import { DRAFT_PREFIX } from "../composer/composer-draft.ts";
import { restoreServerPrefix } from "../composer/stash/stash-restore-storage.ts";
import { fileTreeServerPrefix } from "../file-tree/file-tree-expanded.ts";
import { REPLY_COMMENTS_PREFIX } from "../reply-comments/reply-comment-store.ts";
import { UNSENT_PREFIX } from "../retry-edit/resend-unsent-record.ts";
import { TODO_DISMISSED_PREFIX } from "../todo/todo-dismiss.ts";

/* new per-server stores join this list */

const CHAT_ID_PREFIXES: readonly string[] = [
  DRAFT_PREFIX,
  REPLY_COMMENTS_PREFIX,
  TODO_DISMISSED_PREFIX,
];

const CHAT_SCOPED_PREFIXES: readonly string[] = [UNSENT_PREFIX];

function serverPrefixes(origin: string): string[] {
  return [`${origin}|`, restoreServerPrefix(origin), fileTreeServerPrefix(origin)];
}

function chatOf(key: string, prefix: string, scoped: boolean): string | null {
  if (!key.startsWith(prefix)) {
    return null;
  }

  const rest = key.slice(prefix.length);

  return scoped ? (rest.split(":")[0] ?? null) : rest;
}

function isChatRecord(key: string, chats: ReadonlySet<string>): boolean {
  const exact = CHAT_ID_PREFIXES.map((prefix) => chatOf(key, prefix, false));
  const scoped = CHAT_SCOPED_PREFIXES.map((prefix) => chatOf(key, prefix, true));

  return [...exact, ...scoped].some((chat) => chat !== null && chats.has(chat));
}

export function serverKeys(
  keys: readonly string[],
  origin: string,
  chats: readonly string[],
): string[] {
  const prefixes = serverPrefixes(origin);
  const owned = new Set(chats);

  return keys.filter(
    (key) => prefixes.some((prefix) => key.startsWith(prefix)) || isChatRecord(key, owned),
  );
}
