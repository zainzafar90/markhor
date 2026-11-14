import type { ReactElement } from "react";

import { ArrowIcon } from "../art/arrow-icons.tsx";
import { positionLabel } from "./lightbox-fit.ts";

/* not drawn for one image */
export function LightboxNav(props: {
  index: number;
  count: number;
  onStep(by: 1 | -1): void;
}): ReactElement {
  const { index, count } = props;

  return (
    <nav className="lightbox-nav" aria-label="Images">
      <button
        type="button"
        className="lightbox-arrow"
        aria-label="Previous image"
        disabled={index === 0}
        onClick={() => props.onStep(-1)}
      >
        <ArrowIcon to="left" size={14} />
      </button>
      <span className="lightbox-count tabular">{positionLabel(index, count)}</span>
      <button
        type="button"
        className="lightbox-arrow"
        aria-label="Next image"
        disabled={index === count - 1}
        onClick={() => props.onStep(1)}
      >
        <ArrowIcon to="right" size={14} />
      </button>
    </nav>
  );
}
