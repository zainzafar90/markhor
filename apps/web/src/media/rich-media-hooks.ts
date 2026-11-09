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

/* blob url is revoked on replace or unmount */
export function useMediaSource(read: MediaRead, path: string): MediaSource {
  const [load, setLoad] = useState<MediaLoad>({ kind: "idle" });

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
        setLoad({ kind: "ready", url: URL.createObjectURL(result.value) });
      } else {
        setLoad({ kind: "failed", message: describeFailure(result) });
      }
    });

    return () => {
      live = false;
    };
  }, [load.kind, read, path]);

  const url = readyUrl(load);

  useEffect(() => (url === null ? undefined : () => URL.revokeObjectURL(url)), [url]);

  return { load, start: () => setLoad({ kind: "loading" }) };
}
