/* put the dragged key where the target sits */
export function moveBefore(keys: readonly string[], from: string, target: string): string[] {
  if (from === target || !keys.includes(from) || !keys.includes(target)) {
    return [...keys];
  }

  const rest = keys.filter((key) => key !== from);
  const at = rest.indexOf(target);

  return [...rest.slice(0, at), from, ...rest.slice(at)];
}

/* one step up or down, clamped */
export function moveBy(keys: readonly string[], key: string, step: 1 | -1): string[] {
  const index = keys.indexOf(key);
  const to = index + step;

  if (index === -1 || to < 0 || to >= keys.length) {
    return [...keys];
  }

  const next = [...keys];

  next[index] = keys[to] ?? key;
  next[to] = key;

  return next;
}

export function reorderSlots(saved: readonly string[], shown: readonly string[]): string[] {
  const moving = new Set(shown);
  let at = 0;
  const next = saved.map((key) => {
    if (!moving.has(key)) {
      return key;
    }

    return shown[at++]!;
  });

  return [...next, ...shown.slice(at)];
}
