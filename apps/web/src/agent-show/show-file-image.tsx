import { lazy, Suspense, useRef, useState, type ReactElement } from "react";

import { formatBytes } from "../attachments/attachment-limits.ts";
import { useInView } from "../git/use-in-view.ts";
import { useLocalImage } from "../markdown/blocks/rich-image-hooks.ts";
import { MAX_IMAGE_BYTES, type ShownFile } from "./show-tool-output.ts";
import { fileNameOf } from "./show-file-name.ts";

const ImageGallery = lazy(() =>
  import("../markdown/blocks/gallery/rich-image-gallery.tsx").then((module) => ({
    default: module.ImageGallery,
  })),
);

function Unavailable(): ReactElement {
  return <span className="show-file-gone">Not available</span>;
}

function LoadedImage(props: { path: string }): ReactElement {
  const state = useLocalImage(props.path, "direct");
  const [open, setOpen] = useState(false);
  const name = fileNameOf(props.path);

  if (state.kind === "loading") {
    return <span className="show-image-wait" aria-busy="true" />;
  }

  if (state.kind !== "ready") {
    return <Unavailable />;
  }

  return (
    <>
      <button
        type="button"
        className="show-image-open"
        aria-label={`Open image ${name}`}
        onClick={() => setOpen(true)}
      >
        <img className="show-image-img" src={state.url} alt={name} decoding="async" />
      </button>
      {open && (
        <Suspense fallback={null}>
          <ImageGallery
            images={[{ src: state.url, alt: name }]}
            start={0}
            onClose={() => setOpen(false)}
          />
        </Suspense>
      )}
    </>
  );
}

/* no request until near the screen */
export function ShowFileImage(props: { file: ShownFile }): ReactElement {
  const box = useRef<HTMLDivElement>(null);
  const near = useInView(box);
  const [seen, setSeen] = useState(false);
  const { path, size } = props.file;

  if (near && !seen) {
    setSeen(true);
  }

  return (
    <figure className="show-image">
      <div className="show-image-box" ref={box}>
        {size > MAX_IMAGE_BYTES ? <Unavailable /> : seen && <LoadedImage path={path} />}
      </div>
      <figcaption className="show-file-meta" title={path}>
        <span className="show-file-name">{fileNameOf(path)}</span>
        <span className="show-file-size">{formatBytes(size)}</span>
      </figcaption>
    </figure>
  );
}
