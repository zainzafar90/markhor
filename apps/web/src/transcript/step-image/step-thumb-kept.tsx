import { lazy, Suspense, useEffect, useRef, useState, type ReactElement } from "react";

import type { AttachmentRef } from "../../contract/workspace/attachment-contract.ts";
import { useInView } from "../../git/use-in-view.ts";
import { useKeptImage } from "./use-kept-image.ts";

const ImageViewerDialog = lazy(() =>
  import("../../attachments/image-viewer-dialog.tsx").then((module) => ({
    default: module.ImageViewerDialog,
  })),
);

/* kept copy; slot size never changes */
export function KeptThumb(props: { image: AttachmentRef }): ReactElement {
  const { image } = props;
  const slot = useRef<HTMLSpanElement>(null);
  const near = useInView(slot);
  const state = useKeptImage(image, near);
  const [open, setOpen] = useState(false);

  useEffect(() => {
    if (state.kind === "failed") {
      console.warn("markhor: kept step image not shown", state.message);
    }
  }, [state]);

  return (
    <span className="step-thumb" ref={slot}>
      {state.kind === "ready" && (
        <button
          type="button"
          className="step-thumb-open"
          aria-label={`Open image ${image.name}`}
          onClick={() => setOpen(true)}
        >
          <img
            className="step-thumb-img"
            src={state.url}
            alt=""
            loading="lazy"
            decoding="async"
            draggable={false}
          />
        </button>
      )}
      {open && (
        <Suspense fallback={null}>
          <ImageViewerDialog image={image} onClose={() => setOpen(false)} />
        </Suspense>
      )}
    </span>
  );
}
