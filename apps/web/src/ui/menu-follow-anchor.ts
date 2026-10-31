import { useEffect, type RefObject } from "react";

import {
  isOnScreen,
  placeElement,
  rectOf,
  scrollMovesAnchor,
  viewportSize,
  type Align,
  type Side,
} from "./placement.ts";

/* unrelated scrolling (a streaming transcript) is ignored */
export function useFollowAnchor(
  menu: RefObject<HTMLElement | null>,
  anchor: RefObject<HTMLElement | null>,
  align: Align,
  onClose: (refocus: boolean) => void,
  prefer?: Side,
): void {
  useEffect(() => {
    function follow(event: Event): void {
      const element = menu.current;
      const target = anchor.current;
      const scrolled = event.target instanceof Node ? event.target : null;

      if (!element || !target || !scrollMovesAnchor(scrolled, target)) {
        return;
      }

      const clip = scrolled instanceof Element ? rectOf(scrolled) : null;

      if (isOnScreen(rectOf(target), viewportSize(), clip)) {
        placeElement(element, target, { align, prefer });
      } else {
        onClose(false);
      }
    }

    window.addEventListener("scroll", follow, true);
    window.addEventListener("resize", follow);

    return () => {
      window.removeEventListener("scroll", follow, true);
      window.removeEventListener("resize", follow);
    };
  }, [menu, anchor, align, onClose, prefer]);
}
