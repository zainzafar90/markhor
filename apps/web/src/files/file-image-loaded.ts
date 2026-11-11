import type { FileImage, ImageType } from "../contract/workspace/file-image-contract.ts";

const MEDIA_TYPES: Record<ImageType, string> = {
  png: "image/png",
  jpeg: "image/jpeg",
  gif: "image/gif",
  webp: "image/webp",
  avif: "image/avif",
  ico: "image/x-icon",
  svg: "image/svg+xml",
};

/* svg is shown only through a data url */
export type LoadedImage =
  | { kind: "raster"; type: string; size: number; blob: Blob }
  | { kind: "svg"; type: string; size: number; url: string };

function decode(data: string): Uint8Array<ArrayBuffer> {
  const text = atob(data);
  const bytes = new Uint8Array(text.length);

  for (let at = 0; at < text.length; at += 1) {
    bytes[at] = text.charCodeAt(at);
  }

  return bytes;
}

export function loadedImage(image: FileImage): LoadedImage {
  const type = MEDIA_TYPES[image.media_type];

  if (image.media_type === "svg") {
    return { kind: "svg", type, size: image.size, url: `data:${type};base64,${image.data}` };
  }

  return { kind: "raster", type, size: image.size, blob: new Blob([decode(image.data)], { type }) };
}
