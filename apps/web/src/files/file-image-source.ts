import type { LoadedImage } from "./file-image-loaded.ts";

export type ImageSource = {
  url: string;
  release(): void;
};

/* a blob url keeps this origin, so an svg there could run as a page */
export function imageSource(
  image: LoadedImage,
  makeObjectUrl: (blob: Blob) => string,
  revokeObjectUrl: (url: string) => void,
): ImageSource {
  if (image.kind === "svg") {
    return { url: image.url, release: () => {} };
  }

  const url = makeObjectUrl(image.blob);

  return { url, release: () => revokeObjectUrl(url) };
}
