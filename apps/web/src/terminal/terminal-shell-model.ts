export function shellLabel(index: number, ended: boolean): string {
  return ended ? `Shell ${index + 1} (ended)` : `Shell ${index + 1}`;
}

export function folderName(path: string | null | undefined): string | null {
  const last = (path ?? "")
    .split(/[\\/]/)
    .filter((part) => part !== "")
    .pop();

  return last ?? null;
}
