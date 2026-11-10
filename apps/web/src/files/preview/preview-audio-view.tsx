import { useState, type ReactElement } from "react";

import { formatBytes } from "../../attachments/attachment-limits.ts";
import { useBlobUrl } from "../../media/use-blob-url.ts";

export function AudioPlayer(props: { blob: Blob; name: string }): ReactElement {
  const url = useBlobUrl(props.blob);
  const [broken, setBroken] = useState(false);

  if (broken) {
    return (
      <p className="form-error" role="alert">
        This audio could not be played in this browser.
      </p>
    );
  }

  return (
    <>
      <p className="panel-muted file-viewer-note tabular">{formatBytes(props.blob.size)}</p>
      <div className="file-preview-stage">
        {url !== null && (
          <audio
            className="file-preview-audio"
            src={url}
            controls
            preload="metadata"
            aria-label={props.name}
            onError={() => setBroken(true)}
          />
        )}
      </div>
    </>
  );
}
