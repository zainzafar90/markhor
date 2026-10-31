import { lazy, Suspense, useState, type ReactElement } from "react";

import { FileIcon } from "../art/icon.tsx";
import type { AttachmentRef } from "../contract/workspace/attachment-contract.ts";
import { formatBytes } from "./attachment-limits.ts";
import { useAttachmentThumbnail } from "./use-attachment-thumbnail.ts";
import "../styles/message-attachments.css";

const ImageViewerDialog = lazy(() =>
  import("./image-viewer-dialog.tsx").then((module) => ({ default: module.ImageViewerDialog })),
);

const UNAVAILABLE = "image (not available)";

function ImageThumb(props: { image: AttachmentRef; onOpen(): void }): ReactElement {
  const { image } = props;
  const thumb = useAttachmentThumbnail(image.attachment_id, image.thumbnail);

  if (thumb.kind === "missing" && image.thumbnail) {
    return (
      <li
        className="message-file message-image-gone"
        data-testid="message-image"
        data-state="missing"
      >
        {UNAVAILABLE}
      </li>
    );
  }

  return (
    <li className="message-image" data-testid="message-image" data-state={thumb.kind}>
      <button type="button" aria-label={`Open image ${image.name}`} onClick={props.onOpen}>
        {thumb.kind === "ready" ? (
          <img src={thumb.url} alt={image.name} loading="lazy" draggable={false} />
        ) : (
          <span className="message-image-placeholder">{image.name}</span>
        )}
      </button>
    </li>
  );
}

/* thumbnails and chips; refs only, never bytes */
export function MessageAttachments(props: { refs: readonly AttachmentRef[] }): ReactElement {
  const [open, setOpen] = useState<AttachmentRef | null>(null);

  return (
    <>
      <ul className="message-attachments" aria-label="Attachments">
        {props.refs.map((ref) =>
          ref.kind === "image" ? (
            <ImageThumb key={ref.attachment_id} image={ref} onOpen={() => setOpen(ref)} />
          ) : (
            <li key={ref.attachment_id} className="message-file" data-testid="message-file">
              <FileIcon size={14} />
              <span className="message-file-name">{ref.name}</span>
              <span className="muted">{formatBytes(ref.size)}</span>
            </li>
          ),
        )}
      </ul>
      {open && (
        <Suspense fallback={null}>
          <ImageViewerDialog image={open} onClose={() => setOpen(null)} />
        </Suspense>
      )}
    </>
  );
}
