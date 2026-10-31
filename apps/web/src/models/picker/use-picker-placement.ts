import { useLayoutEffect, type RefObject } from "react";

import { placeElement } from "../../ui/placement.ts";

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
}
