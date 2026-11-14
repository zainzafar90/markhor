import type { CSSProperties } from "react";

import { IMAGE_MIMES } from "../../attachments/attachment-kind.ts";
import { readImageSize, type ImageSize } from "../../attachments/image-header.ts";

/* a data url's header sits in its first bytes */
const SNIFF_CHARS = 4096;

const DATA_URL = /^data:(image\/[a-z]+);base64,([A-Za-z0-9+/]*)/;

export function dataUrlBox(url: string): ImageSize | null {
  const match = DATA_URL.exec(url.slice(0, SNIFF_CHARS + 64));
  const mime = IMAGE_MIMES.find((known) => known === match?.[1]);

  if (match === null || mime === undefined) {
    return null;
  }

  const head = (match[2] ?? "").slice(0, SNIFF_CHARS);

  try {
    const text = atob(head.slice(0, head.length - (head.length % 4)));

    return readImageSize(Uint8Array.from(text, (char) => char.charCodeAt(0)), mime);
  } catch {
    return null;
  }
}

/* null: the fixed hold box keeps loading from moving text */
export function imageBoxStyle(box: ImageSize | null): CSSProperties {
  if (box === null) {
    return {};
  }

  return { width: `${box.width}px`, aspectRatio: `${box.width} / ${box.height}` };
}
