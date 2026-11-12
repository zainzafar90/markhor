import { useCallback, useEffect, useMemo, useRef, type RefObject } from "react";

import { createDeferredStop } from "../run/transcript-deferred-stop.ts";
import {
  isClampSuspect,
  keepsFollowing,
  type FollowState,
  type ScrollReading,
} from "./transcript-follow.ts";

type FollowControl = {
  state: RefObject<FollowState>;
  unstick(): void;
  /* scroller held until pointer release */
  press(): void;
  hold(kind: "pointer" | "key"): void;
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

  const hold = useCallback((releaseOn: readonly string[], resetWrite: boolean) => {
    const release = (): void => {
      pressed.current = false;

      for (const name of releaseOn) {
        window.removeEventListener(name, release);
      }
    };

    pressed.current = true;

    if (resetWrite) {
      state.current.followWrite = null;
    }

    for (const name of releaseOn) {
      window.addEventListener(name, release);
    }
  }, []);
  const press = useCallback(() => hold(["pointerup", "pointercancel"], true), [hold]);
  /* key focus scroll fires a frame after keyup */
  const holdKey = useCallback(() => {
    pressed.current = true;
    requestAnimationFrame(() => requestAnimationFrame(() => (pressed.current = false)));
  }, []);
  const holdKind = useCallback(
    (kind: "pointer" | "key") =>
      kind === "key" ? holdKey() : hold(["pointerup", "pointercancel"], false),
    [hold, holdKey],
  );

  const read = useCallback(
    (reading: ScrollReading, stop: () => void) => {
      const wasStuck = state.current.stuck;
      const stuck = keepsFollowing(state.current, reading, pressed.current);
      const maybeLayout = isClampSuspect(wasStuck, stuck, pressed.current);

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

  return { state, unstick, press, hold: holdKind, read, layoutChanged: deferred.cancel };
}
