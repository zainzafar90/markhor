import type { ImageJob, ImageResult } from "./attachment-image-protocol.ts";
import { fitThumbnail, thumbnailSize } from "./thumbnail-fit.ts";

const HEIC_QUALITY = 0.9;

/* JPEG has no alpha: paint white first */
function draw(bitmap: ImageBitmap, width: number, height: number): OffscreenCanvas {
  const canvas = new OffscreenCanvas(width, height);
  const context = canvas.getContext("2d");

  if (context === null) {
    throw new Error("no 2d canvas in this worker");
  }

  context.fillStyle = "#fff";
  context.fillRect(0, 0, width, height);
  context.drawImage(bitmap, 0, 0, width, height);
  return canvas;
}

async function processImage(job: ImageJob): Promise<ImageResult> {
  let bitmap: ImageBitmap;

  try {
    bitmap = await createImageBitmap(job.blob);
  } catch {
    const reason = job.heic
      ? "This browser cannot read HEIC photos. Export it as JPEG and add it again."
      : "The image could not be read.";

    return { id: job.id, ok: false, reason };
  }

  try {
    const { width, height } = bitmap;
    const converted = job.heic
      ? await draw(bitmap, width, height).convertToBlob({
          type: "image/jpeg",
          quality: HEIC_QUALITY,
        })
      : null;
    const small = thumbnailSize({ width, height });
    const canvas = draw(bitmap, small.width, small.height);
    const thumbnail = await fitThumbnail((quality) =>
      canvas.convertToBlob({ type: "image/jpeg", quality }),
    );

    return { id: job.id, ok: true, width, height, converted, thumbnail };
  } catch (error) {
    return {
      id: job.id,
      ok: false,
      reason: `The image could not be converted (${String(error)}).`,
    };
  } finally {
    bitmap.close();
  }
}

self.addEventListener("message", (event: MessageEvent<ImageJob>) => {
  void processImage(event.data).then((result) => self.postMessage(result, { transfer: [] }));
});
