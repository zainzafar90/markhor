import { useQuery } from "@tanstack/react-query";
import { useEffect, useState, type ReactElement } from "react";

import { failureMessage } from "../api/zenro-api.ts";
import { useAppSession } from "../app/app-context.tsx";
import { formatBytes } from "../attachments/attachment-limits.ts";
import type { RootId } from "../contract/folder-files-contract.ts";
import { imageSource } from "./file-image-source.ts";
import { fileImageKey } from "./file-read-keys.ts";

type Size = { width: number; height: number };

/* the source lives as long as the view; an svg never gets a blob url */
function useImageUrl(blob: Blob | undefined): string | null {
  const [url, setUrl] = useState<string | null>(null);

  useEffect(() => {
    if (blob === undefined) {
      return;
    }

    let live = true;
    let release = (): void => {};

    void imageSource(blob, URL.createObjectURL, URL.revokeObjectURL).then((source) => {
      if (!live) {
        source.release();

        return;
      }

      release = source.release;
      setUrl(source.url);
    });

    return () => {
      live = false;
      release();
    };
  }, [blob]);

  return url;
}

function typeLabel(blob: Blob): string {
  return blob.type.replace("image/", "").replace("svg+xml", "svg").toUpperCase();
}

/* shown only through img from a source that is not a page */
export function FileImageView(props: {
  conversationId: string;
  path: string;
  rootId: RootId;
}): ReactElement {
  const session = useAppSession();
  const [zoomed, setZoomed] = useState(false);
  const [size, setSize] = useState<Size | null>(null);
  const [broken, setBroken] = useState(false);
  const image = useQuery({
    queryKey: fileImageKey(session.environment.key, props.conversationId, props.path, props.rootId),
    queryFn: async (): Promise<Blob> => {
      const result = await session.api.readImage(props.conversationId, props.path, props.rootId);

      if (result.kind !== "ok") {
        throw new Error(failureMessage(result, session.reportUnauthorized));
      }

      return result.value;
    },
    retry: false,
  });
  const url = useImageUrl(image.data);

  if (image.isPending) {
    return <p className="modal-text">Loading…</p>;
  }

  if (image.error) {
    return (
      <p className="form-error" role="alert">
        {image.error.message}
      </p>
    );
  }

  if (broken) {
    return (
      <p className="form-error" role="alert">
        That image could not be drawn.
      </p>
    );
  }

  return (
    <div className="file-image">
      <p className="panel-muted file-viewer-note tabular">
        {typeLabel(image.data)} · {formatBytes(image.data.size)}
        {size && size.width > 0 && ` · ${size.width} × ${size.height}`}
      </p>
      <div className="file-image-stage" data-zoomed={zoomed}>
        {url && (
          <button
            type="button"
            className="file-image-button"
            aria-label={zoomed ? "Fit image to the pane" : "Show image at full size"}
            aria-pressed={zoomed}
            onClick={() => setZoomed(!zoomed)}
          >
            <img
              className="file-image-img"
              src={url}
              alt={props.path}
              decoding="async"
              referrerPolicy="no-referrer"
              onError={() => setBroken(true)}
              onLoad={(event) =>
                setSize({
                  width: event.currentTarget.naturalWidth,
                  height: event.currentTarget.naturalHeight,
                })
              }
            />
          </button>
        )}
      </div>
    </div>
  );
}
