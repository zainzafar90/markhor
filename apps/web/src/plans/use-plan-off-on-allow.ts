import { useEffect, useRef } from "react";

import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { createPlanOffWatch } from "./plan-off-watch.ts";
import { usePlanSetting } from "./use-plan-setting.ts";

/* works while the plan card is unmounted */
export function usePlanOffOnAllow(store: TranscriptStore): void {
  const { choose } = usePlanSetting(store.conversationId);
  const latest = useRef(choose);

  useEffect(() => {
    latest.current = choose;
  });

  useEffect(() => {
    const watch = createPlanOffWatch(
      {
        awaitingIds: store.blocks.awaitingIds,
        get: store.blocks.get,
      },
      () => latest.current("off"),
    );

    watch.check();

    return store.blocks.subscribeAny(watch.check);
  }, [store]);
}
