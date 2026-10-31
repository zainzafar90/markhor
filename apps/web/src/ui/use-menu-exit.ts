import { useCallback, useEffect, useRef, type RefObject } from "react";

export type MenuExit = {
  close(refocus: boolean): void;
  closing: RefObject<boolean>;
};

/* an endless animation would never let a menu close */
export function finiteExits(motions: readonly Animation[]): Promise<Animation>[] {
  return motions
    .filter((motion) => motion.effect?.getComputedTiming().iterations !== Infinity)
    .map((motion) => motion.finished);
}

/* the exit fade finishes before unmounting */
export function useMenuExit(
  menu: RefObject<HTMLElement | null>,
  onClose: (refocus: boolean) => void,
): MenuExit {
  const closing = useRef(false);
  const alive = useRef(true);

  useEffect(() => {
    alive.current = true;

    return () => {
      alive.current = false;
    };
  }, []);

  const close = useCallback(
    (refocus: boolean) => {
      const element = menu.current;

      if (closing.current) {
        return;
      }

      closing.current = true;

      if (!element) {
        onClose(refocus);
        return;
      }

      element.setAttribute("data-closing", "");

      const finish = (): void => {
        if (alive.current) {
          onClose(refocus);
        }
      };

      /* reduced motion: no animations, closes at once */
      void Promise.allSettled(finiteExits(element.getAnimations())).then(finish);
    },
    [menu, onClose],
  );

  return { close, closing };
}
