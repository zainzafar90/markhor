import { use, useEffect, useState } from "react";

import { describeFailure } from "../../api/markhor-api.ts";
import { FileLinksContext } from "../../file-links/file-links-context.ts";
import type { LoadedImage } from "../../files/file-image-loaded.ts";
import { useImageSource } from "../../files/use-image-source.ts";
import { createImageCache } from "./rich-image-cache.ts";
import { localImagePlan } from "./rich-image-rules.ts";

const CACHE_BYTES = 24 * 1024 * 1024;

const CACHE_TTL_MS = 60_000;

const images = createImageCache<LoadedImage>({
  maxBytes: CACHE_BYTES,
  ttlMs: CACHE_TTL_MS,
  now: () => Date.now(),
});

export type LocalImageState =
  | { kind: "label" }
  | { kind: "loading" }
  | { kind: "not_found"; path: string }
  | { kind: "offline" }
  | { kind: "unavailable"; message: string }
  | { kind: "ready"; url: string };

type LoadState =
  | Exclude<LocalImageState, { kind: "ready" }>
  | { kind: "loaded"; image: LoadedImage };

type Loaded = { key: string; state: LoadState };

function useLocalImageLoad(path: string): LoadState {
  const links = use(FileLinksContext);
  const plan = localImagePlan(
    { links: links !== null, index: links?.index ?? null, canRead: links?.readImage != null },
    path,
  );
  const [loaded, setLoaded] = useState<Loaded | null>(null);
  const readImage = links?.readImage ?? null;
  const key = plan.kind === "read" && links !== null ? `${links.scope}:${plan.path}` : "";
  const want = links?.want;
  const readPath = plan.kind === "read" ? plan.path : null;

  useEffect(() => {
    if (readImage !== null) {
      want?.();
    }
  }, [readImage, want]);

  useEffect(() => {
    if (readPath === null || readImage === null) {
      return;
    }

    let live = true;
    const show = (image: LoadedImage): void => {
      if (live) {
        setLoaded({ key, state: { kind: "loaded", image } });
      }
    };
    const hit = images.get(key);

    if (hit !== undefined) {
      void Promise.resolve(hit).then(show);
    } else {
      void readImage(readPath).then((result) => {
        if (!live) {
          return;
        }

        if (result.kind === "ok") {
          images.put(key, result.value);
          show(result.value);
        } else if (result.kind === "rejected" && result.status !== 401) {
          setLoaded({ key, state: { kind: "not_found", path: readPath } });
        } else if (result.kind === "unknown") {
          setLoaded({ key, state: { kind: "offline" } });
        } else {
          setLoaded({ key, state: { kind: "unavailable", message: describeFailure(result) } });
        }
      });
    }

    return () => {
      live = false;
    };
  }, [readPath, readImage, key]);

  if (plan.kind === "label") {
    return { kind: "label" };
  }

  if (plan.kind === "not_found") {
    return plan;
  }

  return plan.kind === "read" && loaded?.key === key ? loaded.state : { kind: "loading" };
}

export function useLocalImage(path: string): LocalImageState {
  const state = useLocalImageLoad(path);
  const url = useImageSource(state.kind === "loaded" ? state.image : undefined);

  if (state.kind !== "loaded") {
    return state;
  }

  return url === null ? { kind: "loading" } : { kind: "ready", url };
}
