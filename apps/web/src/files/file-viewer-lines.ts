export type HitRange = { first: number; last: number };

/* zero-based and clamped; null when no line is shown */
export function hitRange(
  total: number,
  line: number | null,
  endLine: number | null,
): HitRange | null {
  if (line === null || line > total) {
    return null;
  }

  const last = Math.min(Math.max(endLine ?? line, line), total);

  return { first: line - 1, last: last - 1 };
}

export function lineNote(line: number | null, total: number, truncated: boolean): string | null {
  if (line === null || line <= total) {
    return null;
  }

  if (truncated) {
    return `Line ${line.toLocaleString("en-US")} is past what's shown. Open in editor.`;
  }

  return `This file has ${total.toLocaleString("en-US")} lines; line ${line.toLocaleString("en-US")} is past the end.`;
}

export function positionLabel(line: number | null, endLine: number | null): string | null {
  if (line === null) {
    return null;
  }

  return endLine === null || endLine <= line ? `Line ${line}` : `Lines ${line}–${endLine}`;
}
