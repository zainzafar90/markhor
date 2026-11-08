/* ported from T3 Code (MIT): apps/web/src/lib/terminalContext.ts */
import type { ReplyComment } from "./reply-comment-format.ts";

/* bounds one selection; reply quotes stay at 2000 */
export const MAX_TERMINAL_CHARS = 20_000;

/* terminal text can carry escape bytes */
function withoutControls(text: string): string {
  return Array.from(text)
    .filter((char) => char === "\n" || char === "\t" || !/\p{Cc}/u.test(char))
    .join("");
}

export function clipTerminal(raw: string): string {
  const text = withoutControls(raw.replaceAll("\r\n", "\n"))
    .split("\n")
    .map((line) => line.trimEnd())
    .join("\n")
    .replace(/^\n+|\n+$/g, "");
  const points = Array.from(text);

  return points.length > MAX_TERMINAL_CHARS
    ? `${points.slice(0, MAX_TERMINAL_CHARS).join("")}…`
    : text;
}

/* null: nothing selected worth sending */
export function terminalComment(input: {
  id: string;
  label: string;
  from: number;
  to: number;
  raw: string;
}): ReplyComment | null {
  const quote = clipTerminal(input.raw);

  if (quote.trim() === "") {
    return null;
  }

  return {
    id: input.id,
    quote,
    comment: "",
    source: null,
    terminal: {
      label: input.label,
      from: Math.min(input.from, input.to),
      to: Math.max(input.from, input.to),
    },
  };
}
