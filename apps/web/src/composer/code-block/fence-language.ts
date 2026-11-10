export type OpenFence = {
  /* the opening fence line: lineStart..lineEnd, no newline */
  lineStart: number;
  lineEnd: number;
  marker: string;
  language: string;
};

export const OPEN = /^( {0,3})(`{3,}|~{3,})[ \t]*([^\s`]*)[^`]*$/;
const MAX_LANGUAGE = 32;

export const FENCE_LANGUAGES: readonly string[] = [
  "bash",
  "c",
  "cpp",
  "css",
  "diff",
  "go",
  "html",
  "java",
  "javascript",
  "json",
  "markdown",
  "python",
  "rust",
  "sql",
  "swift",
  "toml",
  "tsx",
  "typescript",
  "yaml",
];

export function fenceAtCaret(text: string, caret: number): OpenFence | null {
  let open: OpenFence | null = null;
  let offset = 0;

  for (const line of text.split("\n")) {
    const end = offset + line.length;
    const match = OPEN.exec(line);

    if (open === null && match) {
      open = { lineStart: offset, lineEnd: end, marker: match[2] ?? "", language: match[3] ?? "" };
    } else if (open !== null && closes(line, open.marker)) {
      if (caret <= end && caret >= open.lineStart) {
        return open;
      }

      open = null;
    }

    if (open !== null && caret <= end && caret >= offset) {
      return open;
    }

    offset = end + 1;
  }

  return null;
}

export function closes(line: string, marker: string): boolean {
  if (/^ {4}|^\t/.test(line)) {
    return false;
  }

  const bare = line.trim();

  return bare.length >= marker.length && bare === (marker[0] ?? "").repeat(bare.length);
}

/* keeps the fence line one token */
export function validLanguage(language: string): boolean {
  return language.length <= MAX_LANGUAGE && /^[\w+#.-]*$/.test(language);
}

export function withFenceLanguage(text: string, fence: OpenFence, language: string): string {
  const indent = /^ */.exec(text.slice(fence.lineStart, fence.lineEnd))?.[0] ?? "";

  return `${text.slice(0, fence.lineStart)}${indent}${fence.marker}${language}${text.slice(fence.lineEnd)}`;
}
