import { MAX_IMAGE_BYTES, type ShownFile } from "./show-tool-output.ts";

/*
 * Row only when the tool output already says the image is unavailable:
 * it is fixed before first paint. A failure found later keeps the tile.
 */
export function imageIsRow(file: Pick<ShownFile, "size">): boolean {
  return file.size > MAX_IMAGE_BYTES;
}
