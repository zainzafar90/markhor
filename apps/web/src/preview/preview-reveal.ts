/* a page still streaming shows what it has */
export const REVEAL_AFTER_MS = 1_500;

export function openingText(port: number): string {
  return `Opening localhost:${port}…`;
}
