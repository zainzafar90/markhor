export function islandChatSession<S>(
  sessions: readonly S[],
  chats: readonly (readonly { conversation_id: string }[] | undefined)[],
  chatId: string | null,
): S | null {
  if (chatId === null) {
    return null;
  }

  const owner = chats.findIndex((rows) => rows?.some((row) => row.conversation_id === chatId));

  return sessions[owner] ?? null;
}
