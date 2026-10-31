import { MAX_THUMBNAIL_BYTES } from "../contract/workspace/attachment-contract.ts";
import type { ImageSize } from "./image-header.ts";

export const THUMBNAIL_EDGE = 320;

const QUALITIES = [0.82, 0.7, 0.58, 0.46, 0.34, 0.22] as const;

/* never upscales; at least 1 px a side */
export function thumbnailSize(size: ImageSize): ImageSize {
  const scale = Math.min(1, THUMBNAIL_EDGE / Math.max(size.width, size.height));

  return {
    width: Math.max(1, Math.round(size.width * scale)),
    height: Math.max(1, Math.round(size.height * scale)),
  };
}

/* null: no quality fits, send without one */
export async function fitThumbnail(
  encode: (quality: number) => Promise<Blob>,
): Promise<Blob | null> {
  for (const quality of QUALITIES) {
    const blob = await encode(quality);

    if (blob.size <= MAX_THUMBNAIL_BYTES) {
      return blob;
    }
  }

  return null;
}
