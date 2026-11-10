import { fileLanguage } from "../files/file-items.ts";
import type { PatchLine } from "./diff-patch.ts";

/* equals worker HIGHLIGHT_LIMIT_CHARS; not imported, keeps grammars out */
export const DIFF_SYNTAX_LIMIT_CHARS = 100_000;

export type SyntaxSource = { text: string; language: string };

/* one entry per patch line; hunk and meta lines are blank */
export function syntaxSource(path: string, lines: readonly PatchLine[]): SyntaxSource | null {
  const language = fileLanguage(path);
  const text = lines
    .map((line) => (line.kind === "hunk" || line.kind === "meta" ? "" : line.text))
    .join("\n");

  return language === null || text.length > DIFF_SYNTAX_LIMIT_CHARS ? null : { text, language };
}
