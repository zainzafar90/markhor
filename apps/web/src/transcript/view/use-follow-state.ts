import { useCallback, useEffect, useMemo, useRef, type RefObject } from "react";

import { createDeferredStop } from "../run/transcript-deferred-stop.ts";
import {
  keepsFollowing,
  shrankUnderReader,
  type FollowState,
  type ScrollReading,
} from "./transcript-follow.ts";

type FollowControl = {
  state: RefObject<FollowState>;
  unstick(): void;
  /* scroller held until pointer release */
  press(): void;
  read(reading: ScrollReading, stop: () => void): void;
  /* size change: its scroll was layout, not input */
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
      /* browser clamps scrollTop on shrink without input */
      const maybeLayout =
        wasStuck && !stuck && !pressed.current && shrankUnderReader(state.current, reading);

      state.current = {
        stuck: stuck || maybeLayout,
        lastTop: reading.scrollTop,
        lastMax: reading.scrollHeight - reading.clientHeight,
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
