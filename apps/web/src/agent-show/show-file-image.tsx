import { lazy, Suspense, useEffect, useRef, useState, type ReactElement } from "react";

import { formatBytes } from "../attachments/attachment-limits.ts";
import { useInView } from "../git/use-in-view.ts";
import { useLocalImage } from "../markdown/blocks/rich-image-hooks.ts";
import { ShowFileLine } from "./show-file-line.tsx";
import { fileNameOf, middleTruncate } from "./show-file-name.ts";
import { imageIsRow } from "./show-file-image-rule.ts";
import type { ShownFile } from "./show-tool-output.ts";

const ImageGallery = lazy(() =>
  import("../markdown/blocks/gallery/rich-image-gallery.tsx").then((module) => ({
    default: module.ImageGallery,
  })),
);

function LoadedImage(props: { path: string; onGone(): void }): ReactElement | null {
  const state = useLocalImage(props.path, "direct");
  const [open, setOpen] = useState(false);
  const name = fileNameOf(props.path);
  const gone = state.kind !== "loading" && state.kind !== "ready";
  const { onGone } = props;

  useEffect(() => {
    if (gone) {
      onGone();
    }
  }, [gone, onGone]);

  if (state.kind === "loading") {
    return <span className="show-tile-wait" aria-busy="true" />;
  }

  if (state.kind !== "ready") {
    return null;
  }

  return (
    <>
      <button
        type="button"
        className="show-tile-open"
        aria-label={`Open image ${name}`}
        onClick={() => setOpen(true)}
      >
        <img
          className="show-tile-img"
          src={state.url}
          alt={name}
          decoding="async"
          onError={props.onGone}
        />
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

/* fixed tile; no request until near the screen */
export function ShowFileImage(props: { file: ShownFile }): ReactElement {
  const box = useRef<HTMLDivElement>(null);
  const near = useInView(box);
  const [seen, setSeen] = useState(false);
  const [gone, setGone] = useState(false);
  const { path, size } = props.file;

  if (near && !seen) {
    setSeen(true);
  }

  if (imageIsRow(props.file)) {
    return <ShowFileLine file={props.file} gone onOpen={null} />;
  }

  return (
    <figure className="show-tile">
      <div className="show-tile-box" ref={box}>
        {gone && <span className="show-tile-gone">not available</span>}
        {seen && !gone && <LoadedImage path={path} onGone={() => setGone(true)} />}
      </div>
      <figcaption className="show-tile-meta" title={path}>
        <span className="show-tile-name">{middleTruncate(fileNameOf(path))}</span>
        <span className="show-file-size">{formatBytes(size)}</span>
      </figcaption>
    </figure>
  );
}
