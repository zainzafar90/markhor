import { use, useEffect, useState } from "react";

import { describeFailure } from "../api/zenro-api.ts";
import { FileLinksContext } from "../file-links/file-links-context.ts";
import { createImageCache } from "./rich-image-cache.ts";
import { localImagePlan } from "./rich-image-rules.ts";

const CACHE_BYTES = 24 * 1024 * 1024;

const CACHE_TTL_MS = 60_000;

const images = createImageCache<Blob>({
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

type Loaded = { key: string; state: LocalImageState };

/* the file list and the image read decide; the agent's text never fetches */
export function useLocalImage(path: string): LocalImageState {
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
    let url: string | null = null;
    const show = (blob: Blob): void => {
      if (live) {
        url = URL.createObjectURL(blob);
        setLoaded({ key, state: { kind: "ready", url } });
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

      if (url !== null) {
        URL.revokeObjectURL(url);
      }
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
