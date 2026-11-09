import type { ApiResult } from "../../api/api-result.ts";
import type { ShareItem } from "../../contract/transfer/share-contract.ts";

/* export-order index to data URI */
export type ShareImages = ReadonlyMap<number, string>;

export type ImageFetch = (index: number) => Promise<ApiResult<Blob>>;

const STEP = 0x8000;
const SHOWN_TYPES = new Set(["image/png", "image/jpeg", "image/gif", "image/webp"]);

export function imageCount(items: readonly ShareItem[]): number {
  return items.reduce((sum, item) => sum + (item.kind === "user" ? item.attachments.length : 0), 0);
}

async function dataUri(blob: Blob): Promise<string> {
  const bytes = new Uint8Array(await blob.arrayBuffer());
  let binary = "";

  for (let at = 0; at < bytes.length; at += STEP) {
    binary += String.fromCharCode(...bytes.subarray(at, at + STEP));
  }

  return `data:${blob.type};base64,${btoa(binary)}`;
}

/* one at a time, never parallel */
export async function loadShareImages(
  items: readonly ShareItem[],
  fetchImage: ImageFetch,
  signal?: AbortSignal,
): Promise<ShareImages> {
  const images = new Map<number, string>();
  const total = imageCount(items);

  for (let index = 0; index < total; index += 1) {
    if (signal?.aborted) {
      break;
    }

    const reply = await fetchImage(index);

    if (reply.kind === "ok" && SHOWN_TYPES.has(reply.value.type)) {
      images.set(index, await dataUri(reply.value));
    }
  }

  return images;
}
