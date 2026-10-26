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

/* Map order is age order, oldest first */
export function createImageCache<T extends Sized>(options: ImageCacheOptions): ImageCache<T> {
  const entries = new Map<string, Entry<T>>();
  let used = 0;

  function drop(key: string, entry: Entry<T>): void {
    entries.delete(key);
    used -= entry.image.size;
  }

  return {
    get(key) {
      const entry = entries.get(key);

      if (entry === undefined) {
        return undefined;
      }

      if (options.now() - entry.at >= options.ttlMs) {
        drop(key, entry);

        return undefined;
      }

      return entry.image;
    },
    put(key, image) {
      const previous = entries.get(key);

      if (previous !== undefined) {
        drop(key, previous);
      }

      if (image.size > options.maxBytes) {
        return;
      }

      entries.set(key, { image, at: options.now() });
      used += image.size;

      for (const [oldest, entry] of entries) {
        if (used <= options.maxBytes) {
          break;
        }

        drop(oldest, entry);
      }
    },
  };
}
