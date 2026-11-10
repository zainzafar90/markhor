/* viewed chat plus the 4 most recent */
export const WARM_LIMIT = 5;

type WarmTouch = { recent: string[]; evicted: string[] };

/* most recent first; held chats never evicted */
export function touchWarm(
  recent: readonly string[],
  id: string,
  held: { has(id: string): boolean },
  limit: number = WARM_LIMIT,
): WarmTouch {
  const next = [id, ...recent.filter((other) => other !== id)];
  const evicted: string[] = [];

  while (next.length > limit) {
    const oldest = next.findLastIndex((other) => !held.has(other));

    if (oldest < 0) {
      break;
    }
    evicted.push(...next.splice(oldest, 1));
  }

  return { recent: next, evicted };
}
