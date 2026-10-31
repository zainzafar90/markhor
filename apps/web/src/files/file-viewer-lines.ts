import type { RootId } from "../contract/workspace/folder-files-contract.ts";
import type { FileRef } from "../file-links/file-link-scan.ts";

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

/* newlines the highlighted span leaves outside */
export function hitSeparators(total: number, range: HitRange): { before: boolean; after: boolean } {
  return { before: range.first > 0, after: range.last < total - 1 };
}

export type ViewerTarget = {
  path: string;
  rootId?: RootId;
  line?: number | null;
  endLine?: number | null;
  column?: number | null;
};

export function viewerProps(ref: FileRef): Required<ViewerTarget> {
  return {
    path: ref.path,
    rootId: ref.rootId ?? null,
    line: ref.line,
    endLine: ref.endLine,
    column: ref.column,
  };
}

export function editorRef(target: ViewerTarget): FileRef {
  return {
    path: target.path,
    line: target.line ?? null,
    endLine: target.endLine ?? null,
    column: target.column ?? null,
  };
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
