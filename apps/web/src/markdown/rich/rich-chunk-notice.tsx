import { useSyncExternalStore, type ReactElement } from "react";

import "../../styles/rich-chunk-notice.css";
import { chunkFailure } from "./rich-chunk-failure.ts";

export function RichChunkNotice(): ReactElement | null {
  const failed = useSyncExternalStore(chunkFailure.subscribe, chunkFailure.failed);

  if (!failed) {
    return null;
  }

  return (
    <div className="chunk-notice" role="alert">
      <span>Some formatting did not load. Reload the page to try again.</span>
      <button type="button" className="button small" onClick={() => window.location.reload()}>
        Reload
      </button>
    </div>
  );
}
