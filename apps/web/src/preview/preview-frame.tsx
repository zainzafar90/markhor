import { useEffect, useState, type ReactElement } from "react";

import { PreviewOpening } from "./preview-opening.tsx";
import { REVEAL_AFTER_MS } from "./preview-reveal.ts";
import { WIDTHS, type PreviewWidth } from "./preview-more-items.ts";
import { frameStyle } from "./zoom/preview-frame-style.ts";
import { usePreviewZoom } from "./zoom/preview-zoom-store.ts";

/* no top navigation, no permissions */
const SANDBOX =
  "allow-scripts allow-forms allow-same-origin allow-popups allow-popups-to-escape-sandbox";

export function PreviewFrame(props: {
  url: string;
  port: number;
  title: string;
  width: PreviewWidth;
  onLoaded(url: string): void;
}): ReactElement {
  const [revealed, setRevealed] = useState(false);
  const zoom = usePreviewZoom();
  const style = frameStyle(WIDTHS[props.width], zoom);

  useEffect(() => {
    const timer = setTimeout(() => setRevealed(true), REVEAL_AFTER_MS);

    return () => clearTimeout(timer);
  }, []);

  return (
    <div className="preview-stage">
      {!revealed && <PreviewOpening port={props.port} />}
      <iframe
        className="preview-frame"
        data-revealed={revealed}
        style={style}
        src={props.url}
        title={props.title}
        sandbox={SANDBOX}
        allow=""
        referrerPolicy="no-referrer"
        onLoad={() => {
          setRevealed(true);
          props.onLoaded(props.url);
        }}
      />
    </div>
  );
}
