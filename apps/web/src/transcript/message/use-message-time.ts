import { useSyncExternalStore } from "react";

import { browserMinuteTick } from "./minute-tick.ts";
import { messageTime } from "./message-time.ts";

/* a string snapshot: a row renders again only when its words change */
export function useMessageTime(sentAt: string | undefined): string | null {
  return useSyncExternalStore(browserMinuteTick.subscribe, () =>
    sentAt === undefined ? null : messageTime(sentAt, Date.now()),
  );
}
