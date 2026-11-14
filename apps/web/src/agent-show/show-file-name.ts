const MAX_SHOWN = 22;

export function fileNameOf(path: string): string {
  return path.split("/").at(-1) ?? path;
}

/* keeps the start and the extension */
export function middleTruncate(name: string, max: number = MAX_SHOWN): string {
  if (name.length <= max) {
    return name;
  }

  const tail = Math.ceil((max - 1) / 2);
  const head = max - 1 - tail;

  return `${name.slice(0, head)}…${name.slice(name.length - tail)}`;
}
