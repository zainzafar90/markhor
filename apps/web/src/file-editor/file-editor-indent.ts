export type IndentEdit = { start: number; end: number; insert: string };

export function indentEdit(text: string, start: number, end: number): IndentEdit {
  if (start === end) {
    return { start, end, insert: "  " };
  }

  const first = text.lastIndexOf("\n", start - 1) + 1;
  const last = text[end - 1] === "\n" ? end - 1 : end;

  return { start: first, end: last, insert: text.slice(first, last).replace(/^/gm, "  ") };
}
