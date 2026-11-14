import { MAX_IMAGE_BYTES, type ShownFile } from "./show-tool-output.ts";

/* row only when known up front */
export function imageIsRow(file: Pick<ShownFile, "size">): boolean {
  return file.size > MAX_IMAGE_BYTES;
}
