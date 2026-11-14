import type { ShownFile } from "../agent-show/show-tool-output.ts";

/* the server refuses larger pages */
export const MAX_PAGE_BYTES = 5 * 1024 * 1024;

const PAGE_NAME = /\.html?$/i;

export function isPageFile(file: ShownFile): boolean {
  return file.kind === "file" && file.size <= MAX_PAGE_BYTES && PAGE_NAME.test(file.path);
}
