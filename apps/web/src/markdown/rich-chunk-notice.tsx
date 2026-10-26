import { useSyncExternalStore, type ReactElement } from "react";

import "../styles/rich-chunk-notice.css";
import { chunkFailure } from "./rich-chunk-failure.ts";

/* drafts live in local storage, so a reload keeps them */
export function RichChunkNotice(): ReactElement | null {
  const failed = useSyncExternalStore(chunkFailure.subscribe, chunkFailure.failed);

  if (!failed) {
    return null;
  }

  return (
    <div className="chunk-notice" role="alert">
      <span>Some formatting did not load. Reload to try again; your drafts are kept.</span>
      <button type="button" className="button small" onClick={() => window.location.reload()}>
        Reload
      </button>
    </div>
  );
}
