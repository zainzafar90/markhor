import { useCallback, useEffect, type ReactElement } from "react";

import { formatBytes } from "../../attachments/attachment-limits.ts";
import { useAppSession } from "../../app/app-context.tsx";
import type { RootId } from "../../contract/workspace/folder-files-contract.ts";
import { useMediaSource } from "../../media/rich-media-hooks.ts";

type Props = { conversationId: string; path: string; rootId: RootId };

/* streams by link; whole download when refused */
export function AudioPreview(props: Props): ReactElement {
  const { api } = useAppSession();
  const { conversationId, rootId } = props;
  const read = useCallback(
    (path: string) => api.readMedia(conversationId, path, rootId),
    [api, conversationId, rootId],
  );
  const link = useCallback(
    (path: string) => api.linkMedia(conversationId, path, rootId),
    [api, conversationId, rootId],
  );
  const source = useMediaSource(read, props.path, link);
  const { load, start } = source;

  useEffect(start, [start]);

  if (load.kind === "failed") {
    return (
      <p className="form-error" role="alert">
        {load.message}
      </p>
    );
  }

  if (load.kind !== "ready") {
    return (
      <div className="file-preview-stage">
        <p className="modal-text">Loading…</p>
      </div>
    );
  }

  return (
    <>
      <p className="panel-muted file-viewer-note tabular">{formatBytes(load.size)}</p>
      <div className="file-preview-stage">
        <audio
          className="file-preview-audio"
          src={load.url}
          controls
          preload="metadata"
          aria-label={props.path}
          onError={source.playerFailed}
        />
      </div>
    </>
  );
}
