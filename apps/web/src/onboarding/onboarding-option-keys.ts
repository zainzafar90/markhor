export function optionMove(key: string, index: number, count: number): number | null {
  if (count < 1) {
    return null;
  }

  switch (key) {
    case "ArrowRight":
    case "ArrowDown": {
      return (index + 1) % count;
    }
    case "ArrowLeft":
    case "ArrowUp": {
      return (index - 1 + count) % count;
    }
    case "Home": {
      return 0;
    }
    case "End": {
      return count - 1;
    }
    default: {
      return null;
    }
  }
}

/* roving tab stop: chosen, else first */
export function tabStop(chosen: number, index: number): boolean {
  return chosen < 0 ? index === 0 : index === chosen;
}
