export type ListEdit = { text: string; caret: number };

const ITEM = /^([ \t]*)(?:([-*])|(\d{1,9})\.)( \[[ xX]\])? /;

/* Enter at the end of a list item: next marker, or end the list */
export function continueList(text: string, start: number, end: number): ListEdit | null {
  if (start !== end) {
    return null;
  }

  const lineStart = text.lastIndexOf("\n", start - 1) + 1;
  const found = text.indexOf("\n", start);
  const lineEnd = found === -1 ? text.length : found;

  /* only at the end of the line */
  if (start !== lineEnd) {
    return null;
  }

  const line = text.slice(lineStart, lineEnd);
  const match = ITEM.exec(line);

  if (match === null) {
    return null;
  }

  const [marker, indent = "", bullet, number, task] = match;

  if (line.length === marker.length) {
    return { text: text.slice(0, lineStart) + text.slice(lineEnd), caret: lineStart };
  }

  const next = bullet === undefined ? `${Number(number) + 1}.` : bullet;
  const insert = `\n${indent}${next} ${task === undefined ? "" : "[ ] "}`;

  return {
    text: text.slice(0, lineEnd) + insert + text.slice(lineEnd),
    caret: lineEnd + insert.length,
  };
}
