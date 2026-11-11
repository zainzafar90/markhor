import type { PatchLine } from "../git/diff-patch.ts";

const MARK: Record<string, string> = { add: "+ ", del: "- ", context: "  " };

/* null: only headers in the range */
export function rangeComment(
  lines: readonly PatchLine[],
  a: number,
  b: number,
): { quote: string; from: number; to: number } | null {
  const picked = lines
    .slice(Math.min(a, b), Math.max(a, b) + 1)
    .filter((line) => line.kind === "add" || line.kind === "del" || line.kind === "context");
  const hasNew = picked.some((line) => line.newNo !== null);
  const numbers = picked.flatMap((line) => {
    const no = hasNew ? line.newNo : line.oldNo;

    return no === null ? [] : [no];
  });

  if (picked.length === 0 || numbers.length === 0) {
    return null;
  }

  const quote = picked.map((line) => `${MARK[line.kind] ?? ""}${line.text}`).join("\n");

  return { quote, from: Math.min(...numbers), to: Math.max(...numbers) };
}
