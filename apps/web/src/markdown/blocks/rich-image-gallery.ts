export type GalleryImage = { src: string; alt: string };

/* wraps at both ends */
export function stepIndex(index: number, count: number, step: 1 | -1): number {
  return count <= 0 ? 0 : (((index + step) % count) + count) % count;
}

/* position of src in the list, or -1 */
export function startIndex(images: readonly GalleryImage[], src: string): number {
  return images.findIndex((image) => image.src === src);
}

/* loaded images in one reply, in order */
export function replyImages(from: Element): GalleryImage[] {
  const root = from.closest(".markdown");

  if (root === null) {
    return [];
  }

  return [...root.querySelectorAll<HTMLImageElement>("img.rich-image-img")].map((img) => ({
    src: img.currentSrc || img.src,
    alt: img.alt,
  }));
}
