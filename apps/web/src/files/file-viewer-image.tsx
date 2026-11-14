import { useQuery } from "@tanstack/react-query";
import { Suspense, useState, type ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { formatBytes } from "../attachments/attachment-limits.ts";
import { fileItem } from "../lightbox/items/lightbox-item.ts";
import { LazyLightbox } from "../lightbox/lightbox-lazy.tsx";
import type { RootId } from "../contract/workspace/folder-files-contract.ts";
import type { LoadedImage } from "./file-image-loaded.ts";
import { fileImageQuery } from "./files-queries.ts";
import { useImageSource } from "./use-image-source.ts";
import { FileCacheStatus } from "./file-cache-status.tsx";

type Size = { width: number; height: number };

function typeLabel(image: LoadedImage): string {
  return image.type.replace("image/", "").replace("svg+xml", "svg").toUpperCase();
}

/* shown only via img, from a non-page source */
export function FileImageView(props: {
  conversationId: string;
  path: string;
  rootId: RootId;
}): ReactElement {
  const session = useAppSession();
  const [open, setOpen] = useState(false);
  const [size, setSize] = useState<Size | null>(null);
  const [broken, setBroken] = useState(false);
  const image = useQuery(fileImageQuery(session, props.conversationId, props.path, props.rootId));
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
      <div className="file-image-stage">
        {url && (
          <button
            type="button"
            className="file-image-button"
            aria-label="Open image"
            onClick={() => setOpen(true)}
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
      {open && (
        <Suspense fallback={null}>
          <LazyLightbox
            items={[fileItem(props.conversationId, props.path, props.rootId)]}
            start={0}
            onClose={() => setOpen(false)}
          />
        </Suspense>
      )}
    </div>
  );
}
