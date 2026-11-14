import { useEffect, useRef, type ReactElement } from "react";

import type { AttachmentRef } from "../../contract/workspace/attachment-contract.ts";
import { useInView } from "../../git/use-in-view.ts";
import { useLightbox } from "../../lightbox/chat/lightbox-context.ts";
import { attachmentItem } from "../../lightbox/items/lightbox-item.ts";
import { useKeptImage } from "./use-kept-image.ts";

/* kept copy; slot size never changes */
export function KeptThumb(props: { image: AttachmentRef }): ReactElement {
  const { image } = props;
  const slot = useRef<HTMLSpanElement>(null);
  const near = useInView(slot);
  const state = useKeptImage(image, near);
  const lightbox = useLightbox();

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
          onClick={() => lightbox.open(attachmentItem(image, state.url))}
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
    </span>
  );
}
