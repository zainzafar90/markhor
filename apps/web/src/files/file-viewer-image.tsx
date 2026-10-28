import { useQuery } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";

import { apiValue } from "../api/api-value.ts";
import { useAppSession } from "../app/app-context.tsx";
import { formatBytes } from "../attachments/attachment-limits.ts";
import type { RootId } from "../contract/folder-files-contract.ts";
import type { LoadedImage } from "./file-image-loaded.ts";
import { fileImageKey } from "./file-read-keys.ts";
import { useImageSource } from "./use-image-source.ts";
import { FileCacheStatus } from "./file-cache-status.tsx";

type Size = { width: number; height: number };

function typeLabel(image: LoadedImage): string {
  return image.type.replace("image/", "").replace("svg+xml", "svg").toUpperCase();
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
    queryFn: () =>
      apiValue(session, session.api.readImage(props.conversationId, props.path, props.rootId)),
    retry: false,
  });
  const url = useImageSource(image.data);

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
      <FileCacheStatus updatedAt={image.dataUpdatedAt} />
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
