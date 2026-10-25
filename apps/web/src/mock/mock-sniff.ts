import type { ImageMime } from "../attachments/attachment-kind.ts";

function starts(bytes: Uint8Array, prefix: readonly number[], at = 0): boolean {
  return prefix.every((byte, index) => bytes[at + index] === byte);
}

/* magic bytes, as the server checks them */
export async function sniffImage(blob: Blob): Promise<ImageMime | null> {
  const bytes = new Uint8Array(await blob.slice(0, 16).arrayBuffer());

  if (starts(bytes, [0x89, 0x50, 0x4e, 0x47])) {
    return "image/png";
  }

  if (starts(bytes, [0xff, 0xd8, 0xff])) {
    return "image/jpeg";
  }

  if (starts(bytes, [0x47, 0x49, 0x46, 0x38])) {
    return "image/gif";
  }

  if (starts(bytes, [0x52, 0x49, 0x46, 0x46]) && starts(bytes, [0x57, 0x45, 0x42, 0x50], 8)) {
    return "image/webp";
  }

  return null;
}
