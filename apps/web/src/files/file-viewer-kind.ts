import type { FileIndex } from "../file-links/file-link-scan.ts";
import { fileLanguage } from "./file-items.ts";

export type ViewerKind =
  | "image"
  | "markdown"
  | "text"
  | "csv"
  | "notebook"
  | "font"
  | "audio"
  | "pdf"
  | "office"
  | "html";

const IMAGE_EXTENSIONS = new Set(["png", "jpg", "jpeg", "gif", "webp", "avif", "ico", "svg"]);

const MARKDOWN_EXTENSIONS = new Set(["md", "markdown"]);

const HTML_EXTENSIONS = new Set(["html", "htm"]);

const CSV_EXTENSIONS = new Set(["csv", "tsv"]);

const FONT_EXTENSIONS = new Set(["ttf", "otf", "woff", "woff2"]);

const OFFICE_EXTENSIONS = new Set(["docx", "xlsx", "pptx"]);

const AUDIO_EXTENSIONS = new Set(["mp3", "m4a", "aac", "wav", "flac", "ogg", "oga", "opus"]);

/* name picks viewer; server still sniffs bytes */
export function viewerKind(path: string): ViewerKind {
  const extension = fileLanguage(path);

  if (extension !== null && IMAGE_EXTENSIONS.has(extension)) {
    return "image";
  }

  if (extension !== null && MARKDOWN_EXTENSIONS.has(extension)) {
    return "markdown";
  }

  if (extension !== null && HTML_EXTENSIONS.has(extension)) {
    return "html";
  }

  if (extension === "ipynb") {
    return "notebook";
  }

  if (extension !== null && CSV_EXTENSIONS.has(extension)) {
    return "csv";
  }

  if (extension !== null && FONT_EXTENSIONS.has(extension)) {
    return "font";
  }

  if (extension === "pdf") {
    return "pdf";
  }

  if (extension !== null && OFFICE_EXTENSIONS.has(extension)) {
    return "office";
  }

  return extension !== null && AUDIO_EXTENSIONS.has(extension) ? "audio" : "text";
}

/* these are fetched as bytes, never as text */
export function isBinaryKind(kind: ViewerKind): boolean {
  return (
    kind === "image" || kind === "font" || kind === "audio" || kind === "pdf" || kind === "office"
  );
}

export function hasSourceToggle(kind: ViewerKind): boolean {
  return kind === "markdown" || kind === "html" || kind === "csv" || kind === "notebook";
}

/* typed names start at the markdown file's folder */
export function folderIndex(root: string, files: readonly string[], folder: string): FileIndex {
  const rootPrefix = root.endsWith("/") ? root : `${root}/`;

  return { rootPrefix, paths: new Set(files), folder };
}
