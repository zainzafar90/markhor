import { highlightLines } from "../markdown/code/markdown-highlight.ts";
import type { CodeLine, CodeSpan } from "../markdown/parse/markdown-tree.ts";

type PositionedSpan = CodeSpan & { start: number; end: number };

export function highlightEditorWindow(
  text: string,
  language: string | null,
): (start: number, end: number) => CodeLine {
  const spans: PositionedSpan[] = [];
  let offset = 0;

  for (const line of highlightLines(text, language, Infinity)) {
    for (const span of line) {
      spans.push({ ...span, start: offset, end: offset + span.text.length });
      offset += span.text.length;
    }

    offset += 1;
  }

  return (start, end) => {
    let low = 0;
    let high = spans.length;

    while (low < high) {
      const middle = (low + high) >>> 1;

      if (spans[middle]!.end <= start) {
        low = middle + 1;
      } else {
        high = middle;
      }
    }

    const visible: CodeLine = [];

    for (let at = low; at < spans.length; at += 1) {
      const span = spans[at]!;

      if (span.start >= end) {
        break;
      }

      visible.push({
        tone: span.tone,
        text: span.text.slice(Math.max(start - span.start, 0), end - span.start),
      });
    }

    return visible;
  };
}
