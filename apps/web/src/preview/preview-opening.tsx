import type { ReactElement } from "react";

import "../styles/pane-skeletons.css";
import { openingText } from "./preview-reveal.ts";

export function PreviewOpening(props: { port: number }): ReactElement {
  return (
    <div className="preview-opening" role="status">
      <p className="panel-muted">{openingText(props.port)}</p>
      <div className="pane-progress" aria-hidden="true" />
    </div>
  );
}
