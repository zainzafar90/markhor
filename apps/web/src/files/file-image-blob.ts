import type { FileImage, ImageType } from "../contract/file-image-contract.ts";

const MEDIA_TYPES: Record<ImageType, string> = {
  png: "image/png",
  jpeg: "image/jpeg",
  gif: "image/gif",
  webp: "image/webp",
  avif: "image/avif",
  svg: "image/svg+xml",
};

/* an image type only: an object URL of it is never a document */
export function imageBlob(image: FileImage): Blob {
  const text = atob(image.data);
  const bytes = new Uint8Array(text.length);

  for (let at = 0; at < text.length; at += 1) {
    bytes[at] = text.charCodeAt(at);
  }

  return new Blob([bytes], { type: MEDIA_TYPES[image.media_type] });
}
