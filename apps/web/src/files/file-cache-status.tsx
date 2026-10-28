import type { ReactElement } from "react";

import { useSyncSnapshot } from "../app/app-context.tsx";
import { fileCacheNote } from "./file-cache-note.ts";

export function FileCacheStatus(props: { updatedAt: number }): ReactElement | null {
  const { connection } = useSyncSnapshot();
  const note = fileCacheNote(connection === "offline", props.updatedAt);

  return note === null ? null : (
    <p className="panel-muted file-viewer-note" role="status">
      {note}
    </p>
  );
}
