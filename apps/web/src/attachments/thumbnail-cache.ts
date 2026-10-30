import type { ApiResult } from "../api/markhor-api.ts";

/* 4 MiB of 30 KiB thumbnails: about 130 */
export const THUMBNAIL_BUDGET_BYTES = 4 * 1024 * 1024;

export type ThumbnailState =
  | { kind: "loading" }
  | { kind: "ready"; url: string }
  | { kind: "missing" }
  | { kind: "failed"; message: string };

type Entry = { url: string; bytes: number };

export type ThumbnailCache = {
  get(key: string): string | null;
  put(key: string, blob: Blob): string;
  usedBytes(): number;
};

/* Map order is recency; evicted URLs are revoked */
export function createThumbnailCache(
  budget = THUMBNAIL_BUDGET_BYTES,
  urls: Pick<typeof URL, "createObjectURL" | "revokeObjectURL"> = URL,
): ThumbnailCache {
  const entries = new Map<string, Entry>();
  let used = 0;

  return {
    get(key) {
      const entry = entries.get(key);

      if (!entry) {
        return null;
      }

      entries.delete(key);
      entries.set(key, entry);
      return entry.url;
    },
    put(key, blob) {
      const url = urls.createObjectURL(blob);

      entries.set(key, { url, bytes: blob.size });
      used += blob.size;

      for (const [oldest, entry] of entries) {
        if (used <= budget || oldest === key) {
          break;
        }

        entries.delete(oldest);
        used -= entry.bytes;
        urls.revokeObjectURL(entry.url);
      }

      return url;
    },
    usedBytes: () => used,
  };
}

const shared = createThumbnailCache();

const missing = new Set<string>();

const loading = new Map<string, Promise<ThumbnailState>>();

/* one fetch per thumbnail, however many rows ask */
export function loadThumbnail(
  key: string,
  fetchBytes: () => Promise<ApiResult<Blob>>,
): Promise<ThumbnailState> {
  const cached = shared.get(key);

  if (cached !== null) {
    return Promise.resolve({ kind: "ready", url: cached });
  }

  if (missing.has(key)) {
    return Promise.resolve({ kind: "missing" });
  }

  const pending =
    loading.get(key) ??
    fetchBytes().then((result): ThumbnailState => {
      loading.delete(key);

      if (result.kind === "ok") {
        return { kind: "ready", url: shared.put(key, result.value) };
      }

      if (result.kind === "rejected" && result.status === 404) {
        missing.add(key);
        return { kind: "missing" };
      }

      return {
        kind: "failed",
        message: result.kind === "unknown" ? result.reason : result.error.message,
      };
    });

  loading.set(key, pending);
  return pending;
}

export function cachedThumbnail(key: string): string | null {
  return shared.get(key);
}
