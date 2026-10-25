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
