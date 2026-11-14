import { useQuery } from "@tanstack/react-query";
import { useEffect, useState } from "react";

import { failureMessage } from "../../api/markhor-api.ts";
import { useAppSession } from "../../app/app-context.tsx";
import { fileImageQuery } from "../../files/files-queries.ts";
import { useImageSource } from "../../files/use-image-source.ts";
import { useLocalImage } from "../../markdown/blocks/rich-image-hooks.ts";
import type { RootId } from "../../contract/workspace/folder-files-contract.ts";

export const UNAVAILABLE = "image (not available)";

export type Full =
  | { kind: "loading" }
  | { kind: "ready"; url: string }
  | { kind: "failed"; message: string };

/* full size loads only when shown */
export function useAttachmentFull(id: string): Full {
  const session = useAppSession();
  const [full, setFull] = useState<Full>({ kind: "loading" });

  useEffect(() => {
    let url: string | null = null;
    let live = true;

    void session.api.attachmentBytes(id, "content").then((result) => {
      if (!live) {
        return;
      }

      if (result.kind !== "ok") {
        const gone = result.kind === "rejected" && result.status === 404;

        setFull({
          kind: "failed",
          message: gone ? UNAVAILABLE : failureMessage(result, session.reportUnauthorized),
        });
        return;
      }

      url = URL.createObjectURL(result.value);
      setFull({ kind: "ready", url });
    });

    return () => {
      live = false;

      if (url !== null) {
        URL.revokeObjectURL(url);
      }
    };
  }, [id, session]);

  return full;
}

export function usePathFull(path: string): Full {
  const state = useLocalImage(path, "direct");

  if (state.kind === "ready") {
    return { kind: "ready", url: state.url };
  }

  if (state.kind === "loading") {
    return { kind: "loading" };
  }

  return { kind: "failed", message: UNAVAILABLE };
}

export function useFileFull(conversationId: string, path: string, rootId: RootId): Full {
  const session = useAppSession();
  const image = useQuery(fileImageQuery(session, conversationId, path, rootId));
  const url = useImageSource(image.data);

  if (image.error) {
    return { kind: "failed", message: image.error.message };
  }

  return url === null ? { kind: "loading" } : { kind: "ready", url };
}
