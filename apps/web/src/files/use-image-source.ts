import { useEffect, useState } from "react";

import type { LoadedImage } from "./file-image-loaded.ts";
import { imageSource } from "./file-image-source.ts";

type Held = { image: LoadedImage; url: string };

/* the url lives as long as the view; null until it is made */
export function useImageSource(image: LoadedImage | undefined): string | null {
  const [held, setHeld] = useState<Held | null>(null);

  useEffect(() => {
    if (image === undefined) {
      return;
    }

    let live = true;
    let release = (): void => {};

    queueMicrotask(() => {
      if (!live) {
        return;
      }

      const source = imageSource(image, URL.createObjectURL, URL.revokeObjectURL);

      release = source.release;
      setHeld({ image, url: source.url });
    });

    return () => {
      live = false;
      release();
    };
  }, [image]);

  return held !== null && held.image === image ? held.url : null;
}
