/* push(...items) overflows the call stack on huge rows */
export function appendAll<T>(into: T[], items: readonly T[]): void {
  for (const item of items) {
    into.push(item);
  }
}
