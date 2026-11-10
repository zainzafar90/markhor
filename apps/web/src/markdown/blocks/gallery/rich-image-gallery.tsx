import { useState, type KeyboardEvent, type ReactElement } from "react";

import { ModalDialog } from "../../../shell/modal-dialog.tsx";
import { stepIndex, type GalleryImage } from "./rich-image-gallery.ts";

export function ImageGallery(props: {
  images: readonly GalleryImage[];
  start: number;
  onClose(): void;
}): ReactElement {
  const [index, setIndex] = useState(props.start);
  const { images } = props;
  const image = images[index] ?? images[0];
  const many = images.length > 1;

  function step(by: 1 | -1): void {
    setIndex((current) => stepIndex(current, images.length, by));
  }

  function onKeyDown(event: KeyboardEvent): void {
    if (!many || (event.key !== "ArrowLeft" && event.key !== "ArrowRight")) {
      return;
    }

    event.preventDefault();
    step(event.key === "ArrowRight" ? 1 : -1);
  }

  return (
    <ModalDialog title={image?.alt || "Image"} onClose={props.onClose} wide>
      {/* eslint-disable-next-line jsx-a11y/no-static-element-interactions */}
      <div className="image-gallery" onKeyDown={onKeyDown}>
        <img className="image-viewer-image" src={image?.src} alt={image?.alt} />
        {many && (
          <div className="image-gallery-bar">
            <button type="button" className="button small" onClick={() => step(-1)}>
              Previous
            </button>
            <span className="muted tabular" aria-live="polite">
              {index + 1} of {images.length}
            </span>
            <button type="button" className="button small" onClick={() => step(1)}>
              Next
            </button>
          </div>
        )}
      </div>
    </ModalDialog>
  );
}
