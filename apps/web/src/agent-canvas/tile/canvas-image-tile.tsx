import { memo, type ReactElement } from "react";

import { useMarkPathShown } from "../../lightbox/chat/lightbox-loaded.ts";
import { useLocalImage } from "../../markdown/blocks/rich-image-hooks.ts";
import { tileLabel } from "../canvas-text.ts";
import type { CanvasItem } from "../layout/canvas-items.ts";

type ImageProps = { item: CanvasItem; onOpen(path: string): void };

function Face(props: ImageProps & { url: string | null; gone: boolean }): ReactElement {
  const { item, url, gone } = props;

  return (
    <>
      <button
        type="button"
        className="canvas-face"
        disabled={gone}
        aria-label={tileLabel(item, item.name, gone)}
        onClick={() => props.onOpen(item.path)}
      >
        {url !== null && <img className="canvas-image" src={url} alt="" decoding="async" />}
        {gone && <span className="canvas-note">not available</span>}
      </button>
      <span className="canvas-caption">{item.name}</span>
    </>
  );
}

function NearImage(props: ImageProps): ReactElement {
  const state = useLocalImage(props.item.path, "direct");
  const ready = state.kind === "ready";

  useMarkPathShown(props.item.path, ready);

  return (
    <Face {...props} url={ready ? state.url : null} gone={state.kind !== "loading" && !ready} />
  );
}

/* fixed frame; read only when near */
export const CanvasImageTile = memo(function CanvasImageTile(
  props: ImageProps & { near: boolean },
): ReactElement {
  return props.near ? <NearImage {...props} /> : <Face {...props} url={null} gone={false} />;
});
