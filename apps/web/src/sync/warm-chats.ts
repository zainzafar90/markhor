/* viewed chat plus the 4 most recent */
export const WARM_LIMIT = 5;

export type WarmTouch = { recent: string[]; evicted: string[] };

/* most recent first; viewed chat never evicted */
export function touchWarm(
  recent: readonly string[],
  id: string,
  viewed: string | null,
  limit: number = WARM_LIMIT,
): WarmTouch {
  const next = [id, ...recent.filter((other) => other !== id)];
  const evicted: string[] = [];

  while (next.length > limit) {
    const oldest = next.findLastIndex((other) => other !== viewed);

    evicted.push(...next.splice(oldest, 1));
  }

  return { recent: next, evicted };
}
