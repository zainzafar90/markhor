import { createBudgetMap } from "../parse/markdown-budget-map.ts";

export type ImageCacheOptions = {
  maxBytes: number;
  /* a rewritten file must show again soon */
  ttlMs: number;
  now(): number;
};

type Sized = { size: number };

type Entry<T extends Sized> = { image: T; at: number };

export type ImageCache<T extends Sized> = {
  get(key: string): T | undefined;
  put(key: string, image: T): void;
};

export function createImageCache<T extends Sized>(options: ImageCacheOptions): ImageCache<T> {
  const entries = createBudgetMap<Entry<T>>(options.maxBytes);

  return {
    get(key) {
      const entry = entries.get(key);

      if (entry === undefined) {
        return undefined;
      }

      if (options.now() - entry.at >= options.ttlMs) {
        entries.delete(key);

        return undefined;
      }

      return entry.image;
    },
    put(key, image) {
      entries.set(key, { image, at: options.now() }, image.size);
    },
  };
}
