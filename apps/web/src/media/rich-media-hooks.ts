import { useEffect, useState } from "react";

import { describeFailure } from "../api/markhor-api.ts";
import type { MediaRead } from "./media-api.ts";

type MediaLoad =
  | { kind: "idle" }
  | { kind: "loading" }
  | { kind: "failed"; message: string }
  | { kind: "ready"; url: string };

export type MediaSource = { load: MediaLoad; start(): void };

export function readyUrl(load: MediaLoad): string | null {
  return load.kind === "ready" ? load.url : null;
}

export type UrlOwner = { own(blob: Blob): string; release(): void };

/* owns the blob url from creation */
export function urlOwner(create: (blob: Blob) => string, revoke: (url: string) => void): UrlOwner {
  let held: string | null = null;
  const release = (): void => {
    if (held !== null) {
      revoke(held);
      held = null;
    }
  };

  return {
    own: (blob) => {
      release();
      held = create(blob);

      return held;
    },
    release,
  };
}

/* blob url is revoked on replace or unmount */
export function useMediaSource(read: MediaRead, path: string): MediaSource {
  const [load, setLoad] = useState<MediaLoad>({ kind: "idle" });
  const [owner] = useState(() =>
    urlOwner(
      (blob) => URL.createObjectURL(blob),
      (url) => URL.revokeObjectURL(url),
    ),
  );

  useEffect(() => {
    if (load.kind !== "loading") {
      return;
    }

    let live = true;

    void read(path).then((result) => {
      if (!live) {
        return;
      }

      if (result.kind === "ok") {
        setLoad({ kind: "ready", url: owner.own(result.value) });
      } else {
        setLoad({ kind: "failed", message: describeFailure(result) });
      }
    });

    return () => {
      live = false;
    };
  }, [load.kind, read, path, owner]);

  useEffect(() => () => owner.release(), [owner]);

  return { load, start: () => setLoad({ kind: "loading" }) };
}
