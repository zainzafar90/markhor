import { useEffect, useLayoutEffect, type RefObject } from "react";

import { placeElement } from "../../ui/placement.ts";

const MAX_HEIGHT = 560;
const HEIGHT_SHARE = 0.78;

/* opens above the trigger; late content keeps its bottom edge there */
export function usePickerPlacement(
  root: RefObject<HTMLElement | null>,
  input: RefObject<HTMLInputElement | null>,
  anchor: RefObject<HTMLElement | null>,
  content: readonly unknown[],
): void {
  useLayoutEffect(() => {
    const element = root.current;

    if (!element || !anchor.current) {
      return;
    }

    if (typeof element.showPopover === "function") {
      element.showPopover();
    }

    placeElement(element, anchor.current, { align: "end", prefer: "above" });
    input.current?.focus({ preventScroll: true });
  }, [root, input, anchor]);

  useLayoutEffect(() => {
    if (root.current && anchor.current) {
      placeElement(root.current, anchor.current, { align: "end", prefer: "above" });
    }
    /* eslint-disable-next-line react-hooks/exhaustive-deps */
  }, [root, anchor, ...content]);

  useEffect(() => {
    const visual = window.visualViewport;
    const element = root.current;

    if (!visual || !element) {
      return;
    }

    const fit = (): void => {
      element.style.maxHeight = `${Math.round(Math.min(MAX_HEIGHT, visual.height * HEIGHT_SHARE))}px`;

      if (anchor.current) {
        placeElement(element, anchor.current, { align: "end", prefer: "above" });
      }
    };

    fit();
    visual.addEventListener("resize", fit);

    return () => visual.removeEventListener("resize", fit);
  }, [root, anchor]);
}
