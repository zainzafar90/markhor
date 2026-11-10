import { useSyncExternalStore } from "react";

import { timestampSetting } from "../../feel/feel-timestamp.ts";
import { browserMinuteTick } from "./minute-tick.ts";
import { messageTime } from "./message-time.ts";

function subscribe(listener: () => void): () => void {
  const stopTick = browserMinuteTick.subscribe(listener);
  const stopSetting = timestampSetting.subscribe(listener);

  return () => {
    stopTick();
    stopSetting();
  };
}

/* string snapshot: rerender only when words change */
export function useMessageTime(sentAt: string | undefined): string | null {
  return useSyncExternalStore(subscribe, () =>
    sentAt === undefined
      ? null
      : messageTime(sentAt, Date.now(), undefined, timestampSetting.get()),
  );
}
