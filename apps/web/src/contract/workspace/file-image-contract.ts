import { fail, readExact, readUuid } from "../contract-reader.ts";
import type { RootId } from "./folder-files-contract.ts";

/* over the cap is refused, never cut */
export const IMAGE_READ_CAP_BYTES = 8 * 1024 * 1024;

export const IMAGE_TYPES = ["png", "jpeg", "gif", "webp", "avif", "svg"] as const;

/* sniffed from bytes, never the name */
export type ImageType = (typeof IMAGE_TYPES)[number];

/* same path rules as the text read */
export type FileImage = {
  environment_id: string;
  root_id: RootId;
  path: string;
  size: number;
  media_type: ImageType;
  data: string;
};

const BASE64 = /^[A-Za-z0-9+/]*={0,2}$/;

/* bytes the padded base64 text decodes to */
export function decodedLength(data: string): number {
  const padding = data.length - data.replace(/=+$/, "").length;

  return (data.length / 4) * 3 - padding;
}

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

  if (data.length % 4 !== 0 || !BASE64.test(data)) {
    return fail("file_image.data", "expected padded base64");
  }

  const actual = decodedLength(data);

  if (actual > IMAGE_READ_CAP_BYTES) {
    return fail("file_image.data", "an image over the cap is never sent");
  }

  if (actual !== size) {
    return fail("file_image.size", "the declared size is not the real byte length");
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
