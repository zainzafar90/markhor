import { useEffect, useState } from "react";

import { describeFailure } from "../api/markhor-api.ts";
import type { MediaRead } from "./media-api.ts";

type MediaLoad =
  | { kind: "idle" }
  | { kind: "loading" }
  | { kind: "failed"; message: string }
  | { kind: "ready"; url: string };

export type MediaSource = { load: MediaLoad; start(): void };

/* blob url is revoked on unmount */
export function useMediaSource(read: MediaRead, path: string): MediaSource {
  const [load, setLoad] = useState<MediaLoad>({ kind: "idle" });

  useEffect(() => {
    if (load.kind !== "loading") {
      return;
    }

    let live = true;
    let made: string | null = null;

    void read(path).then((result) => {
      if (!live) {
        return;
      }

      if (result.kind === "ok") {
        made = URL.createObjectURL(result.value);
        setLoad({ kind: "ready", url: made });
      } else {
        setLoad({ kind: "failed", message: describeFailure(result) });
      }
    });

    return () => {
      live = false;

      if (made !== null) {
        URL.revokeObjectURL(made);
      }
    };
  }, [load.kind, read, path]);

  return { load, start: () => setLoad({ kind: "loading" }) };
}
