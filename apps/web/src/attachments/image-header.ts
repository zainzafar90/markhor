import type { ImageMime } from "./attachment-kind.ts";

export type ImageSize = { width: number; height: number };

/* decoding more than this can crash a phone tab */
export const MAX_DECODE_PIXELS = 64_000_000;

/* headers and HEIC metadata sit in the first MiB */
export const HEADER_BYTES = 1024 * 1024;

export function tooManyPixels(size: ImageSize): boolean {
  return size.width > MAX_DECODE_PIXELS / size.height;
}

function ascii(view: DataView, offset: number, length: number): string {
  let text = "";

  for (let index = 0; index < length && offset + index < view.byteLength; index += 1) {
    text += String.fromCharCode(view.getUint8(offset + index));
  }

  return text;
}

function sized(width: number, height: number): ImageSize | null {
  return width > 0 && height > 0 ? { width, height } : null;
}

function jpegSize(view: DataView): ImageSize | null {
  let offset = 2;

  while (offset + 9 < view.byteLength) {
    if (view.getUint8(offset) !== 0xff) {
      return null;
    }

    const marker = view.getUint8(offset + 1);
    const isFrame = marker >= 0xc0 && marker <= 0xcf && ![0xc4, 0xc8, 0xcc].includes(marker);

    if (isFrame) {
      return sized(view.getUint16(offset + 7), view.getUint16(offset + 5));
    }

    offset += 2 + view.getUint16(offset + 2);
  }

  return null;
}

function webpSize(view: DataView): ImageSize | null {
  const chunk = ascii(view, 12, 4);

  if (chunk === "VP8 " && view.byteLength >= 30) {
    return sized(view.getUint16(26, true) & 0x3fff, view.getUint16(28, true) & 0x3fff);
  }

  if (chunk === "VP8L" && view.byteLength >= 25) {
    const bits = view.getUint32(21, true);

    return sized((bits & 0x3fff) + 1, ((bits >>> 14) & 0x3fff) + 1);
  }

  if (chunk === "VP8X" && view.byteLength >= 30) {
    const u24 = (at: number): number => view.getUint16(at, true) | (view.getUint8(at + 2) << 16);

    return sized(u24(24) + 1, u24(27) + 1);
  }

  return null;
}

/* null: unreadable header, never a guessed size */
export function readImageSize(bytes: Uint8Array, mime: ImageMime): ImageSize | null {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);

  try {
    switch (mime) {
      case "image/png": {
        return ascii(view, 12, 4) === "IHDR" ? sized(view.getUint32(16), view.getUint32(20)) : null;
      }
      case "image/gif": {
        return ascii(view, 0, 3) === "GIF"
          ? sized(view.getUint16(6, true), view.getUint16(8, true))
          : null;
      }
      case "image/jpeg": {
        return view.getUint16(0) === 0xffd8 ? jpegSize(view) : null;
      }
      case "image/webp": {
        return ascii(view, 8, 4) === "WEBP" ? webpSize(view) : null;
      }
    }
  } catch (error) {
    if (error instanceof RangeError) {
      return null;
    }

    throw error;
  }
}

type Box = { start: number; end: number };

function findBox(view: DataView, start: number, end: number, type: string): Box | null {
  let offset = start;

  while (offset + 8 <= end) {
    const size = view.getUint32(offset);

    if (size < 8 || offset + size > end) {
      return null;
    }

    if (ascii(view, offset + 4, 4) === type) {
      return { start: offset + 8, end: offset + size };
    }

    offset += size;
  }

  return null;
}

/* ISO-BMFF: meta > iprp > ipco > ispe */
export function readHeicSize(bytes: Uint8Array): ImageSize | null {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const meta = findBox(view, 0, view.byteLength, "meta");
  const iprp = meta && findBox(view, meta.start + 4, meta.end, "iprp");
  const ipco = iprp && findBox(view, iprp.start, iprp.end, "ipco");
  let largest: ImageSize | null = null;
  const end = ipco?.end ?? 0;
  let ispe = ipco && findBox(view, ipco.start, end, "ispe");

  while (ispe !== null && ispe.start + 12 <= ispe.end) {
    const size = sized(view.getUint32(ispe.start + 4), view.getUint32(ispe.start + 8));

    if (size && (!largest || size.width * size.height > largest.width * largest.height)) {
      largest = size;
    }

    ispe = findBox(view, ispe.end, end, "ispe");
  }

  return largest;
}
