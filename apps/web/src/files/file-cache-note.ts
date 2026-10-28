export function fileCacheNote(offline: boolean, updatedAt: number): string | null {
  if (!offline || updatedAt <= 0) {
    return null;
  }

  return `Offline · file read ${new Date(updatedAt).toLocaleString()}`;
}
