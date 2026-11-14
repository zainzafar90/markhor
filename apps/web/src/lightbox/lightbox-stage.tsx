import type { ReactElement } from "react";

import { actualWidthSize, canExpand, fitSize, type Size } from "./lightbox-fit.ts";
import type { LightboxItem } from "./items/lightbox-item.ts";
import type { Full } from "./items/use-lightbox-full.ts";

export function knownSize(item: LightboxItem): Size | null {
  return item.width !== null && item.height !== null && item.width > 0 && item.height > 0
    ? { width: item.width, height: item.height }
    : null;
}

type StageProps = {
  item: LightboxItem;
  full: Full;
  box: Size;
  /* measured from the loaded image */
  natural: Size | null;
  actual: boolean;
  onMeasure(size: Size): void;
  onToggle(): void;
};

function shownSize(natural: Size, box: Size, open: boolean): Size {
  return open ? actualWidthSize(natural, box) : fitSize(natural, box);
}

/* thumbnail holds the final size meanwhile */
export function LightboxStage(props: StageProps): ReactElement {
  const { item, full, box, actual } = props;
  const natural = props.natural ?? knownSize(item);
  const expandable = natural !== null && canExpand(natural, box);
  const open = expandable && actual;
  const size = natural === null ? null : shownSize(natural, box, open);
  const src = full.kind === "ready" ? full.url : item.thumb;

  if (full.kind === "failed") {
    return (
      <p className="lightbox-note" role="alert">
        {full.message}
      </p>
    );
  }

  if (src === null) {
    return <p className="lightbox-note">Loading…</p>;
  }

  const image = (
    <img
      className="lightbox-image"
      src={src}
      alt={item.name}
      width={size?.width}
      height={size?.height}
      draggable={false}
      onLoad={(event) => {
        if (full.kind === "ready") {
          props.onMeasure({
            width: event.currentTarget.naturalWidth,
            height: event.currentTarget.naturalHeight,
          });
        }
      }}
    />
  );

  if (!expandable) {
    return image;
  }

  return (
    <button
      type="button"
      className="lightbox-zoom"
      data-open={open}
      aria-label={open ? "Fit image to the window" : "Show image at full width"}
      aria-pressed={open}
      onClick={props.onToggle}
    >
      {image}
    </button>
  );
}
