import { useQueryClient } from "@tanstack/react-query";
import { useCallback, useEffect, useMemo } from "react";

import { useAppSession } from "../app/app-context.tsx";
import type { RootId } from "../contract/workspace/folder-files-contract.ts";
import { warmFileViewer } from "../shell/pane-chunks.ts";
import { createDwell, type Timers } from "./file-prefetch-dwell.ts";
import { createPrefetcher } from "./file-prefetch.ts";
import { fileTextQuery } from "./files-queries.ts";
import { viewerKind } from "./file-viewer-kind.ts";

export type PrefetchHandlers = {
  onPointerEnter(): void;
  onPointerLeave(): void;
  onFocus(): void;
  onBlur(): void;
};

const BROWSER_TIMERS: Timers = {
  set: (run, ms) => window.setTimeout(run, ms),
  clear: (handle) => window.clearTimeout(handle),
};

export function useFilePrefetch(
  conversationId: string,
): (path: string, rootId: RootId) => PrefetchHandlers {
  const session = useAppSession();
  const client = useQueryClient();
  const dwell = useMemo(() => createDwell(BROWSER_TIMERS), []);
  const prefetch = useMemo(() => createPrefetcher(client), [client]);

  useEffect(() => dwell.leave, [dwell]);

  return useCallback(
    (path, rootId) => {
      function enter(): void {
        warmFileViewer();

        if (viewerKind(path) !== "image") {
          dwell.enter(() => {
            prefetch(fileTextQuery(session, conversationId, path, rootId));
          });
        }
      }

      return {
        onPointerEnter: enter,
        onPointerLeave: dwell.leave,
        onFocus: enter,
        onBlur: dwell.leave,
      };
    },
    [prefetch, dwell, session, conversationId],
  );
}
