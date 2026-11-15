import type { ReactElement } from "react";

import { CanvasIcon } from "../../art/panel-icons.tsx";

export function CanvasArtifactsHead(props: { onOpen(): void }): ReactElement {
  return (
    <div className="artifacts-head">
      <span className="artifacts-head-title">Artifacts</span>
      <button type="button" className="artifacts-canvas" onClick={props.onOpen}>
        <CanvasIcon size={14} />
        <span>Canvas</span>
      </button>
    </div>
  );
}
