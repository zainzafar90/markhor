import type { CSSProperties, ReactElement } from "react";

import { WIDTHS, type PreviewWidth } from "./preview-bar.tsx";

/* scripts, forms, popups to new tabs; no top navigation, no permissions */
const SANDBOX =
  "allow-scripts allow-forms allow-same-origin allow-popups allow-popups-to-escape-sandbox";

export function PreviewFrame(props: {
  url: string;
  title: string;
  width: PreviewWidth;
  shown: number;
}): ReactElement {
  const pixels = WIDTHS[props.width];
  const style: CSSProperties = pixels === null ? {} : { width: pixels, maxWidth: "100%" };

  return (
    <div className="preview-stage">
      <iframe
        key={props.shown}
        className="preview-frame"
        style={style}
        src={props.url}
        title={props.title}
        sandbox={SANDBOX}
        allow=""
        referrerPolicy="no-referrer"
      />
    </div>
  );
}
