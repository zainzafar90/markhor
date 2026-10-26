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

/* text typed after the sent text stays; edits inside it stay whole */
export function remainderAfter(current: string, sent: string): string {
  if (sent === "" || !current.startsWith(sent)) {
    return current;
  }

  return current.slice(sent.length).trimStart();
}

/* a late reply must not erase what was added after Send */
export function consumeSubmitted(parts: ConsumeParts, sent: Submitted): void {
  const { conversationId, draft } = parts;
  const now = draft.read();
  const left = remainderAfter(now, sent.draft);

  if (left !== now) {
    draft.set(left);
  }

  parts.staging.take(conversationId, sent.tileIds);
  sent.commentIds.forEach((id) => parts.tray.remove(conversationId, id));
}
