export function groupListFailure(
  label: string,
  groups: readonly unknown[] | undefined,
  error: Error | null,
): string | null {
  if (error === null) {
    return null;
  }

  if (groups === undefined) {
    return `Comparisons on ${label} didn't load: ${error.message}. Chats are shown without comparison groups.`;
  }

  return `Comparisons on ${label} didn't refresh: ${error.message}. Showing the last loaded comparison groups.`;
}
