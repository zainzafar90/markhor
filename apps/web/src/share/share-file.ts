import type { ShareExport, ShareFormat, ShareItem } from "../contract/share-contract.ts";
import type { ShareTheme } from "./share-html-style.ts";

export type ShareFile = { name: string; mime: string; text: string };

export type BuiltFile = { kind: "ok"; file: ShareFile } | { kind: "failed"; reason: string };

/* the page builder loads on demand: it carries the Markdown parser */
export type HtmlRenderer = (input: {
  title: string;
  items: readonly ShareItem[];
  theme: ShareTheme;
}) => string;

const MAX_NAME_CHARS = 60;

const TYPES: Record<ShareFormat, { extension: string; mime: string }> = {
  markdown: { extension: "md", mime: "text/markdown" },
  html: { extension: "html", mime: "text/html" },
};

/* a plain slug: the title decides nothing else about the file */
export function shareFileName(title: string, format: ShareFormat): string {
  const slug = title
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "")
    .slice(0, MAX_NAME_CHARS)
    .replace(/-+$/g, "");

  return `${slug === "" ? "chat" : slug}.${TYPES[format].extension}`;
}

/* the bytes that leave: Markdown from the server, HTML built here */
export function buildShareFile(
  result: ShareExport,
  format: ShareFormat,
  theme: ShareTheme | null,
  html: HtmlRenderer | null,
): BuiltFile {
  const { body } = result;
  const name = shareFileName(result.title, format);
  const { mime } = TYPES[format];

  if (format === "markdown" && body.kind === "markdown") {
    return { kind: "ok", file: { name, mime, text: body.text } };
  }

  if (format === "html" && body.kind === "items") {
    if (theme === null) {
      return { kind: "failed", reason: "The page's colours could not be read." };
    }

    if (html === null) {
      return { kind: "failed", reason: "The page builder has not loaded." };
    }

    const text = html({ title: result.title, items: body.items, theme });

    return { kind: "ok", file: { name, mime, text } };
  }

  return { kind: "failed", reason: "The server answered in a different format than asked." };
}
