/* what one send took from the composer */
export type Submitted = {
  draft: string;
  tileIds: readonly string[];
  commentIds: readonly string[];
};

export type ConsumeParts = {
  conversationId: string;
  draft: { read(): string; set(next: string): void };
  staging: { take(conversationId: string, ids: readonly string[]): unknown };
  tray: { remove(conversationId: string, id: string): void };
};

export function submittedOf(
  draft: string,
  tiles: readonly { id: string }[],
  comments: readonly { id: string }[],
): Submitted {
  return {
    draft,
    tileIds: tiles.map((tile) => tile.id),
    commentIds: comments.map((comment) => comment.id),
  };
}

/* any edit since Send keeps the whole draft */
export function consumeSubmitted(parts: ConsumeParts, sent: Submitted): void {
  const { conversationId, draft } = parts;

  if (draft.read() === sent.draft) {
    draft.set("");
  }

  parts.staging.take(conversationId, sent.tileIds);
  sent.commentIds.forEach((id) => parts.tray.remove(conversationId, id));
}
