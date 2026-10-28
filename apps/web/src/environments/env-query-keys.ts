type EnvKeyBuilder = (envKey: string) => readonly unknown[];

type ChatKeyBuilder = (envKey: string, conversationId: string) => readonly unknown[];

/* every server-data key starts with its environment */
export function envRootKey(envKey: string): readonly unknown[] {
  return ["env", envKey];
}

/* every key of one family, whatever its chat or arguments */
export function familyKey(envKey: string, name: string): readonly unknown[] {
  return ["env", envKey, name];
}

function envFamilyKey(name: string): EnvKeyBuilder {
  return (key) => familyKey(key, name);
}

/* one query family per chat */
export function chatKey(name: string): ChatKeyBuilder {
  return (key, conversationId) => [...familyKey(key, name), conversationId];
}

export const conversationsKey = envFamilyKey("conversations");

/* under the list key, so a list refresh refreshes groups */
export function chatGroupsKey(envKey: string): readonly unknown[] {
  return [...conversationsKey(envKey), "groups"];
}

export const archivedKey = envFamilyKey("archived");

export const warmChatsKey = envFamilyKey("warm-chats");

export const devicesKey = envFamilyKey("devices");

export function projectsKey(key: string, q: string, pages: number): readonly unknown[] {
  return [...familyKey(key, "projects"), q, pages];
}

export function worktreesKey(key: string, projectId: string | null): readonly unknown[] {
  return [...familyKey(key, "worktrees"), projectId ?? "all"];
}

export const chatUsageKey = chatKey("chat-usage");

export const diffKey = chatKey("diff");

/* one chat's turn rows; its turn diffs sit under the same prefix */
export const turnDiffsKey = chatKey("turn-diffs");

export function turnDiffKey(
  key: string,
  conversationId: string,
  runId: string,
  until: string,
): readonly unknown[] {
  return [...turnDiffsKey(key, conversationId), "diff", runId, until];
}

/* kept apart from the lists: a patch never changes for its tree, so lists refreshing leave it be */
export const turnPatchesKey = chatKey("turn-patches");

export function turnPatchKey(
  key: string,
  conversationId: string,
  span: { runId: string; until: string; tree: string },
  path: string,
): readonly unknown[] {
  return [...turnPatchesKey(key, conversationId), span.runId, span.until, span.tree, path];
}

export const gitStatusKey = chatKey("git-status");

export const gitRefreshKey = chatKey("git-refresh");

export const gitProgressKey = chatKey("git-progress");

export const gitMergeOptionsKey = chatKey("git-merge-options");

export function gitBranchesKey(key: string, conversationId: string, q: string): readonly unknown[] {
  return [...chatKey("git-branches")(key, conversationId), q];
}

export const todosKey = chatKey("todos");

export const importStatusKey = chatKey("import-status");

export const timelineKey = chatKey("timeline");

export function timelineTurnsKey(
  key: string,
  conversationId: string,
  slots?: number,
): readonly unknown[] {
  const prefix = [...timelineKey(key, conversationId), "turns"];

  return slots === undefined ? prefix : [...prefix, slots];
}

export function turnPreviewKey(
  key: string,
  conversationId: string,
  ordinal: number,
): readonly unknown[] {
  return [...timelineKey(key, conversationId), "preview", ordinal];
}

export const bookmarksKey = chatKey("bookmarks");

export function sessionsKey(key: string, projectId: string, harness: string): readonly unknown[] {
  return [...familyKey(key, "sessions"), projectId, harness];
}

/* list, detail and checks of one project's PRs; a refresh event drops them together */
export function prFamilyKey(key: string): readonly unknown[] {
  return familyKey(key, "pr");
}

export function prListKey(key: string, projectId: string): readonly unknown[] {
  return [...prFamilyKey(key), projectId, "list"];
}

export function prDetailKey(key: string, projectId: string, number: number): readonly unknown[] {
  return [...prFamilyKey(key), projectId, number, "detail"];
}

export function prChecksKey(key: string, projectId: string, number: number): readonly unknown[] {
  return [...prFamilyKey(key), projectId, number, "checks"];
}

export function prDraftsKey(key: string, projectId: string, number: number): readonly unknown[] {
  return [...prFamilyKey(key), projectId, number, "drafts"];
}

/* kept apart: a patch never changes for its head, so refresh events leave it be */
export function prPatchesKey(key: string, projectId: string, number: number): readonly unknown[] {
  return [...familyKey(key, "pr-patches"), projectId, number];
}

export function prPatchKey(
  key: string,
  projectId: string,
  number: number,
  head: string,
  path: string,
): readonly unknown[] {
  return [...prPatchesKey(key, projectId, number), head, path];
}

export const rewindStateKey = chatKey("rewind");

export function rewindPreviewKey(
  key: string,
  conversationId: string,
  blockId: string,
): readonly unknown[] {
  return [...chatKey("rewind-preview")(key, conversationId), blockId];
}

export const handoffKey = chatKey("handoff");
