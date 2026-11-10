import type { CSSProperties } from "react";

import type { PreviewZoom } from "./preview-zoom-store.ts";

/* box grows to cancel scale */
export function frameStyle(pixels: number | null, zoom: PreviewZoom): CSSProperties {
  const factor = zoom / 100;

  if (factor === 1) {
    return pixels === null ? {} : { flex: "none", width: pixels, maxWidth: "100%" };
  }

  return {
    flex: "none",
    width: pixels === null ? `${100 / factor}%` : pixels / factor,
    maxWidth: `${100 / factor}%`,
    height: `${100 / factor}%`,
    alignSelf: "flex-start",
    transform: `scale(${factor})`,
    transformOrigin: pixels === null ? "top left" : "top center",
  };
}
