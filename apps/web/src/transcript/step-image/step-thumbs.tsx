import { useEffect, type ReactElement } from "react";

import { useLightbox } from "../../lightbox/chat/lightbox-context.ts";
import { pathItem } from "../../lightbox/items/lightbox-item.ts";
import { useMarkPathShown } from "../../lightbox/chat/lightbox-loaded.ts";
import { useLocalImage } from "../../markdown/blocks/rich-image-hooks.ts";
import { stepImageKey, type StepImage } from "./step-image.ts";
import { KeptThumb } from "./step-thumb-kept.tsx";
import "../../styles/step-thumbs.css";

function nameOf(path: string): string {
  return path.split("/").at(-1) ?? path;
}

/* slot reserved; failed image leaves it empty */
function PathThumb(props: { path: string }): ReactElement {
  const { path } = props;
  const state = useLocalImage(path);
  const lightbox = useLightbox();
  useMarkPathShown(path, state.kind === "ready");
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
          onClick={() => lightbox.open(pathItem(path))}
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
