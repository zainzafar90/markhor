import { useCallback, useEffect, useState } from "react";

import type { MediaLinkRead, MediaRead } from "./media-api.ts";
import { pickMedia, type MediaPicked } from "./media-pick.ts";

type MediaLoad =
  | { kind: "idle" }
  | { kind: "loading" }
  | { kind: "failed"; message: string }
  | { kind: "ready"; url: string; size: number; linked: boolean };

/* playerFailed: the element could not play src */
export type MediaSource = { load: MediaLoad; start(): void; playerFailed(): void };

const UNPLAYABLE = "This browser cannot play this file.";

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

function loaded(picked: MediaPicked, owner: UrlOwner): MediaLoad {
  switch (picked.kind) {
    case "link":
      return { kind: "ready", ...picked.value, linked: true };
    case "blob":
      return {
        kind: "ready",
        url: owner.own(picked.value),
        size: picked.value.size,
        linked: false,
      };
    case "failed":
      return picked;
  }
}

/* blob url is revoked on replace or unmount */
export function useMediaSource(
  read: MediaRead,
  path: string,
  link: MediaLinkRead | null,
): MediaSource {
  const [load, setLoad] = useState<MediaLoad>({ kind: "idle" });
  const [linkBroken, setLinkBroken] = useState(false);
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

    void pickMedia(linkBroken ? null : link, read, path).then((picked) => {
      if (live) {
        setLoad(loaded(picked, owner));
      }
    });

    return () => {
      live = false;
    };
  }, [load.kind, read, path, owner, link, linkBroken]);

  useEffect(() => () => owner.release(), [owner]);

  const start = useCallback(() => setLoad({ kind: "loading" }), []);
  const playerFailed = (): void => {
    if (load.kind === "ready" && load.linked) {
      setLinkBroken(true);
      setLoad({ kind: "loading" });
    } else {
      setLoad({ kind: "failed", message: UNPLAYABLE });
    }
  };

  return { load, start, playerFailed };
}
