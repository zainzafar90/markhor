import { useEffect, useRef, type ReactElement } from "react";

import { FileIcon } from "../../art/icon.tsx";
import { useInView } from "../../git/use-in-view.ts";
import { useMarkPathShown } from "../../lightbox/chat/lightbox-loaded.ts";
import { useLocalImage } from "../../markdown/blocks/rich-image-hooks.ts";

function ImageThumb(props: { path: string; onGone(): void }): ReactElement | null {
  const state = useLocalImage(props.path, "direct");
  const gone = state.kind !== "loading" && state.kind !== "ready";
  const { onGone } = props;

  useMarkPathShown(props.path, state.kind === "ready");

  useEffect(() => {
    if (gone) {
      onGone();
    }
  }, [gone, onGone]);

  if (state.kind !== "ready") {
    return null;
  }

  return (
    <img
      className="artifact-thumb-img"
      src={state.url}
      alt=""
      decoding="async"
      onError={props.onGone}
    />
  );
}

/* fixed box; no request until near the screen */
export function ArtifactThumb(props: {
  path: string;
  image: boolean;
  onGone(): void;
}): ReactElement {
  const box = useRef<HTMLSpanElement>(null);
  const near = useInView(box);

  return (
    <span className="artifact-thumb" ref={box} aria-hidden="true">
      {props.image && near ? <ImageThumb path={props.path} onGone={props.onGone} /> : null}
      {!props.image && <FileIcon size={16} />}
    </span>
  );
}
