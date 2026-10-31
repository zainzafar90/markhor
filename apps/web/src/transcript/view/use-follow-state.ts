import { useCallback, useEffect, useMemo, useRef, type RefObject } from "react";

import { createDeferredStop } from "../run/transcript-deferred-stop.ts";
import { keepsFollowing, type FollowState, type ScrollReading } from "./transcript-follow.ts";

export type FollowControl = {
  state: RefObject<FollowState>;
  unstick(): void;
  /* the scroller is held until the pointer is released */
  press(): void;
  read(reading: ScrollReading, stop: () => void): void;
  /* a size change reported: the scroll that came with it was layout */
  layoutChanged(): void;
};

export function useFollowState(): FollowControl {
  const state = useRef<FollowState>({ stuck: true, lastTop: null });
  const pressed = useRef(false);
  const deferred = useMemo(() => createDeferredStop(), []);
  const unstick = useCallback(() => {
    state.current.stuck = false;
    state.current.followWrite = null;
  }, []);

  useEffect(() => deferred.cancel, [deferred]);

  const press = useCallback(() => {
    const release = (): void => {
      pressed.current = false;
      window.removeEventListener("pointerup", release);
      window.removeEventListener("pointercancel", release);
    };

    pressed.current = true;
    state.current.followWrite = null;
    window.addEventListener("pointerup", release);
    window.addEventListener("pointercancel", release);
  }, []);

  const read = useCallback(
    (reading: ScrollReading, stop: () => void) => {
      const wasStuck = state.current.stuck;
      const stuck = keepsFollowing(state.current, reading, pressed.current);
      /* the browser clamps scrollTop when layout shrinks, with no input */
      const maybeLayout = wasStuck && !stuck && !pressed.current;

      state.current = {
        stuck: stuck || maybeLayout,
        lastTop: reading.scrollTop,
        followWrite: null,
      };

      if (maybeLayout) {
        deferred.defer(stop);
      }
    },
    [deferred],
  );

  return { state, unstick, press, read, layoutChanged: deferred.cancel };
}
