import { lazy, Suspense, useEffect, useState, type ReactElement } from "react";

import { useLocalImage } from "../../markdown/blocks/rich-image-hooks.ts";
import { stepImageKey, type StepImage } from "./step-image.ts";
import { KeptThumb } from "./step-thumb-kept.tsx";
import "../../styles/step-thumbs.css";

const ImageGallery = lazy(() =>
  import("../../markdown/blocks/gallery/rich-image-gallery.tsx").then((module) => ({
    default: module.ImageGallery,
  })),
);

function nameOf(path: string): string {
  return path.split("/").at(-1) ?? path;
}

/* slot reserved; failed image leaves it empty */
function PathThumb(props: { path: string }): ReactElement {
  const { path } = props;
  const state = useLocalImage(path);
  const [open, setOpen] = useState(false);
  const failure = state.kind === "ready" || state.kind === "loading" ? null : state.kind;

  useEffect(() => {
    if (failure !== null && failure !== "label") {
      console.warn("markhor: step image not shown", failure, path);
    }
  }, [failure, path]);

  return (
    <span className="step-thumb">
      {state.kind === "ready" && (
        <button
          type="button"
          className="step-thumb-open"
          aria-label={`Open image ${nameOf(path)}`}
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
      {open && state.kind === "ready" && (
        <Suspense fallback={null}>
          <ImageGallery
            images={[{ src: state.url, alt: nameOf(path) }]}
            start={0}
            onClose={() => setOpen(false)}
          />
        </Suspense>
      )}
    </span>
  );
}

/* right-aligned; mounts only with its row */
export function StepThumbs(props: { images: readonly StepImage[] }): ReactElement | null {
  if (props.images.length === 0) {
    return null;
  }

  return (
    <span className="step-thumbs">
      {props.images.map((image) =>
        image.kind === "kept" ? (
          <KeptThumb key={stepImageKey(image)} image={image.ref} />
        ) : (
          <PathThumb key={stepImageKey(image)} path={image.path} />
        ),
      )}
    </span>
  );
}
