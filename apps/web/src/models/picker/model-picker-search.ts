/* lower ranks first; null drops the row */
function wordScore(word: string, label: string, id: string): number | null {
  if (label === word || id === word) {
    return 0;
  }

  if (label.startsWith(word) || id.startsWith(word)) {
    return 1;
  }

  if (label.includes(` ${word}`) || id.includes(`-${word}`) || id.includes(`.${word}`)) {
    return 2;
  }

  return label.includes(word) || id.includes(word) ? 3 : null;
}

/* every word of the query must hit the label or the id */
export function matchScore(query: string, label: string, id: string): number | null {
  const words = query.toLowerCase().split(/\s+/u).filter(Boolean);
  const lowerLabel = label.toLowerCase();
  const lowerId = id.toLowerCase();
  let total = 0;

  for (const word of words) {
    const score = wordScore(word, lowerLabel, lowerId);

    if (score === null) {
      return null;
    }

    total += score;
  }

  return total;
}

/* stable: equal scores keep their order */
export function rankBy<T extends { label: string; id: string }>(
  items: readonly T[],
  query: string,
): T[] {
  if (query.trim() === "") {
    return [...items];
  }

  const scored: { item: T; score: number; at: number }[] = [];

  items.forEach((item, at) => {
    const score = matchScore(query, item.label, item.id);

    if (score !== null) {
      scored.push({ item, score, at });
    }
  });

  return scored.toSorted((a, b) => a.score - b.score || a.at - b.at).map((each) => each.item);
}
