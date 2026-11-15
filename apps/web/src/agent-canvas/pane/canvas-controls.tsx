import type { ReactElement } from "react";

import { zoomText } from "../canvas-text.ts";
import type { ViewApi } from "../view/use-canvas-view.ts";

/* labelled; keys do the same on the board */
export function CanvasControls(props: { api: ViewApi }): ReactElement {
  const { api } = props;

  return (
    <div className="canvas-controls" role="toolbar" aria-label="Canvas zoom">
      <button type="button" aria-label="Zoom out" onClick={() => api.step(-1)}>
        −
      </button>
      <span className="canvas-zoom tabular" aria-live="polite">
        {zoomText(api.view.scale)}
      </span>
      <button type="button" aria-label="Zoom in" onClick={() => api.step(1)}>
        +
      </button>
      <button type="button" aria-label="Fit all tiles" onClick={api.fit}>
        Fit
      </button>
      <button type="button" aria-label="Zoom to 100%" onClick={api.actual}>
        100%
      </button>
    </div>
  );
}
