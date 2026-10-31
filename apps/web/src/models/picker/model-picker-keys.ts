const PAGE = 7;

/* next index for a list key, wrapping at the ends; null: not ours */
export function keyedIndex(key: string, index: number, count: number): number | null {
  if (count === 0) {
    return null;
  }

  switch (key) {
    case "ArrowDown": {
      return (index + 1) % count;
    }
    case "ArrowUp": {
      return index <= 0 ? count - 1 : index - 1;
    }
    case "PageDown": {
      return Math.min(count - 1, index + PAGE);
    }
    case "PageUp": {
      return Math.max(0, index - PAGE);
    }
    default: {
      return null;
    }
  }
}
