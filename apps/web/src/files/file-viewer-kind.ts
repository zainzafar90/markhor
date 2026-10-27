import type { FileIndex } from "../file-links/file-link-scan.ts";
import { fileLanguage } from "./file-items.ts";

export type ViewerKind = "image" | "markdown" | "text";

const IMAGE_EXTENSIONS = new Set(["png", "jpg", "jpeg", "gif", "webp", "avif", "svg"]);

const MARKDOWN_EXTENSIONS = new Set(["md", "markdown"]);

/* the name picks the viewer; the server still sniffs the bytes */
export function viewerKind(path: string): ViewerKind {
  const extension = fileLanguage(path);

  if (extension !== null && IMAGE_EXTENSIONS.has(extension)) {
    return "image";
  }

  if (extension !== null && MARKDOWN_EXTENSIONS.has(extension)) {
    return "markdown";
  }

  return "text";
}

/* every root file; typed names start at the markdown file's folder */
export function folderIndex(root: string, files: readonly string[], folder: string): FileIndex {
  const rootPrefix = root.endsWith("/") ? root : `${root}/`;

  return { rootPrefix, paths: new Set(files), folder };
}
