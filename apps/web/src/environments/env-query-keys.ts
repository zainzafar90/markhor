/* every server-data key starts with its environment */
export function envRootKey(envKey: string): readonly unknown[] {
  return ["env", envKey];
}

export function conversationsKey(envKey: string): readonly unknown[] {
  return ["env", envKey, "conversations"];
}

export function archivedKey(envKey: string): readonly unknown[] {
  return ["env", envKey, "archived"];
}

export function projectsKey(envKey: string, q: string, pages: number): readonly unknown[] {
  return ["env", envKey, "projects", q, pages];
}

export function worktreesKey(envKey: string, projectId: string | null): readonly unknown[] {
  return ["env", envKey, "worktrees", projectId ?? "all"];
}

export function chatUsageKey(envKey: string, conversationId: string): readonly unknown[] {
  return ["env", envKey, "chat-usage", conversationId];
}

export function warmChatsKey(envKey: string): readonly unknown[] {
  return ["env", envKey, "warm-chats"];
}

export function diffKey(envKey: string, conversationId: string): readonly unknown[] {
  return ["env", envKey, "diff", conversationId];
}

/* one chat's turn rows; its turn diffs sit under the same prefix */
export function turnDiffsKey(envKey: string, conversationId: string): readonly unknown[] {
  return ["env", envKey, "turn-diffs", conversationId];
}

export function turnDiffKey(
  envKey: string,
  conversationId: string,
  runId: string,
  until: string,
): readonly unknown[] {
  return [...turnDiffsKey(envKey, conversationId), "diff", runId, until];
}

/* kept apart from the lists: a patch never changes for its tree, so lists refreshing leave it be */
export function turnPatchesKey(envKey: string, conversationId: string): readonly unknown[] {
  return ["env", envKey, "turn-patches", conversationId];
}

export function turnPatchKey(
  envKey: string,
  conversationId: string,
  span: { runId: string; until: string; tree: string },
  path: string,
): readonly unknown[] {
  return [...turnPatchesKey(envKey, conversationId), span.runId, span.until, span.tree, path];
}

export function gitStatusKey(envKey: string, conversationId: string): readonly unknown[] {
  return ["env", envKey, "git-status", conversationId];
}

export function gitRefreshKey(envKey: string, conversationId: string): readonly unknown[] {
  return ["env", envKey, "git-refresh", conversationId];
}

export function gitProgressKey(envKey: string, conversationId: string): readonly unknown[] {
  return ["env", envKey, "git-progress", conversationId];
}

export function todosKey(envKey: string, conversationId: string): readonly unknown[] {
  return ["env", envKey, "todos", conversationId];
}

export function importStatusKey(envKey: string, conversationId: string): readonly unknown[] {
  return ["env", envKey, "import-status", conversationId];
}

export function timelineKey(envKey: string, conversationId: string): readonly unknown[] {
  return ["env", envKey, "timeline", conversationId];
}

export function timelineTurnsKey(
  envKey: string,
  conversationId: string,
  slots?: number,
): readonly unknown[] {
  const prefix = [...timelineKey(envKey, conversationId), "turns"];

  return slots === undefined ? prefix : [...prefix, slots];
}

export function turnPreviewKey(
  envKey: string,
  conversationId: string,
  ordinal: number,
): readonly unknown[] {
  return [...timelineKey(envKey, conversationId), "preview", ordinal];
}

export function bookmarksKey(envKey: string, conversationId: string): readonly unknown[] {
  return ["env", envKey, "bookmarks", conversationId];
}

export function sessionsKey(
  envKey: string,
  projectId: string,
  harness: string,
): readonly unknown[] {
  return ["env", envKey, "sessions", projectId, harness];
}

export function rewindStateKey(envKey: string, conversationId: string): readonly unknown[] {
  return ["env", envKey, "rewind", conversationId];
}
