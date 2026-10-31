import { useEffect, useState } from "react";

import type { ActivityView } from "./activity-index.ts";
import { createThrottle, LABEL_GAP_MS } from "./activity-throttle.ts";
import type { TranscriptStore } from "../store/transcript-store.ts";

/* reads the view at most four times a second; onView must be stable */
export function useActivityFeed(
  store: TranscriptStore,
  runId: string,
  onView: (view: ActivityView) => void,
): void {
  useEffect(() => {
    const throttle = createThrottle(() => onView(store.blocks.activity(runId)), LABEL_GAP_MS);
    const stop = store.blocks.subscribeAny(throttle.call);

    throttle.call();

    return () => {
      stop();
      throttle.cancel();
    };
  }, [store, runId, onView]);
}

/* for the open panel: one render per throttled change */
export function useActivityView(store: TranscriptStore, runId: string): ActivityView {
  const [view, setView] = useState(() => store.blocks.activity(runId));

  useActivityFeed(store, runId, setView);

  return view;
}
