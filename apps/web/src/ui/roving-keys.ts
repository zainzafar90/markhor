export type RovingKey = "ArrowLeft" | "ArrowRight" | "ArrowUp" | "ArrowDown" | "Home" | "End";

const ROVING_KEYS: readonly string[] = [
  "ArrowLeft",
  "ArrowRight",
  "ArrowUp",
  "ArrowDown",
  "Home",
  "End",
];

export function isRovingKey(key: string): key is RovingKey {
  return ROVING_KEYS.includes(key);
}

/* next enabled index, wrapping; current when none */
export function rovingIndex(key: RovingKey, current: number, disabled: readonly boolean[]): number {
  const count = disabled.length;

  if (count === 0) {
    return -1;
  }

  const backwards = key === "ArrowLeft" || key === "ArrowUp" || key === "End";
  const step = backwards ? -1 : 1;
  let start = current + step;

  if (key === "Home") {
    start = 0;
  }

  if (key === "End") {
    start = count - 1;
  }

  for (let offset = 0; offset < count; offset += 1) {
    const index = (((start + step * offset) % count) + count) % count;

    if (disabled[index] !== true) {
      return index;
    }
  }

  return current;
}

/* first item after current whose label starts with the key */
export function typeaheadIndex(key: string, current: number, labels: readonly string[]): number {
  if (key.length !== 1 || key.trim() === "") {
    return -1;
  }

  const wanted = key.toLowerCase();
  const count = labels.length;

  for (let offset = 1; offset <= count; offset += 1) {
    const index = (current + offset) % count;

    if (labels[index]?.toLowerCase().startsWith(wanted)) {
      return index;
    }
  }

  return -1;
}
