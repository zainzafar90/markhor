import type { PatchLine } from "../../diff-patch.ts";

function newNoIn(line: PatchLine | undefined): number | null {
  return line === undefined || line.kind === "hunk" ? null : line.newNo;
}

export function survivingLine(lines: readonly PatchLine[], index: number): number | null {
  const own = newNoIn(lines[index]);

  if (own !== null) {
    return own;
  }

  for (let at = index + 1; at < lines.length && lines[at]?.kind !== "hunk"; at += 1) {
    const found = newNoIn(lines[at]);

    if (found !== null) {
      return found;
    }
  }

  for (let at = index - 1; at >= 0 && lines[at]?.kind !== "hunk"; at -= 1) {
    const found = newNoIn(lines[at]);

    if (found !== null) {
      return found;
    }
  }

  return null;
}
