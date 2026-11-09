import { useMemo } from "react";

import type { CodeLine } from "../markdown/parse/markdown-tree.ts";
import { useHighlightedLines } from "../files/use-highlighted-lines.ts";
import type { PatchLine } from "./diff-patch.ts";
import { syntaxSource } from "./diff-syntax.ts";

/* worker colours; null while pending, plain past the limit */
export function useDiffSyntax(path: string, lines: readonly PatchLine[]): CodeLine[] | null {
  const source = useMemo(() => syntaxSource(path, lines), [path, lines]);

  return useHighlightedLines(path, source?.text ?? "", source?.language ?? null, source !== null);
}
