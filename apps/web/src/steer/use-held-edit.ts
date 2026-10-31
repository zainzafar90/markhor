import { useEffect, useRef, type RefObject } from "react";

import { sendNowHold } from "./send-now-hold.ts";

/* another tab can dequeue; open edit must outlive */
export function useHeldEdit(
  commandId: string,
  draft: string | null,
  rowText: string,
): RefObject<boolean> {
  const mounted = useRef(true);

  useEffect(() => {
    mounted.current = true;

    return () => {
      mounted.current = false;
    };
  }, []);

  useEffect(() => {
    sendNowHold.track(commandId, draft !== null && draft !== rowText ? draft : null);
  }, [commandId, draft, rowText]);

  return mounted;
}
