import { fail, readExact, readUuid } from "./contract-reader.ts";
import type { RootId } from "./folder-files-contract.ts";

/* a larger image is refused, never cut */
export const IMAGE_READ_CAP_BYTES = 8 * 1024 * 1024;

export const IMAGE_TYPES = ["png", "jpeg", "gif", "webp", "avif", "svg"] as const;

/* sniffed from the bytes, never from the file name; svg is shown as an image only */
export type ImageType = (typeof IMAGE_TYPES)[number];

/* same path rules as the text read; data is the whole file in base64 */
export type FileImage = {
  environment_id: string;
  root_id: RootId;
  path: string;
  size: number;
  media_type: ImageType;
  data: string;
};

const BASE64 = /^[A-Za-z0-9+/]*={0,2}$/;

export function readFileImage(value: unknown): FileImage {
  const reply = readExact(value, "file_image", [
    "environment_id",
    "root_id",
    "path",
    "size",
    "media_type",
    "data",
  ]);
  const size = reply.uint("size");
  const data = reply.str("data");

  if (size > IMAGE_READ_CAP_BYTES) {
    return fail("file_image.size", "an image over the cap is never sent");
  }

  if (data.length % 4 !== 0 || !BASE64.test(data)) {
    return fail("file_image.data", "expected padded base64");
  }

  return {
    environment_id: readUuid(reply, "environment_id"),
    root_id: reply.nullableStr("root_id"),
    path: reply.str("path"),
    size,
    media_type: reply.oneOf("media_type", IMAGE_TYPES),
    data,
  };
}
