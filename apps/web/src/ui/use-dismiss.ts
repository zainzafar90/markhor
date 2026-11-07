import { useEffect, type RefObject } from "react";

/* closes on Escape or a press outside */
export function useDismiss(
  open: boolean,
  close: () => void,
  root: RefObject<HTMLElement | null>,
  capture = true,
): void {
  useEffect(() => {
    if (!open) {
      return;
    }

    const onKey = (event: KeyboardEvent): void => {
      if (event.key !== "Escape") {
        return;
      }

      /* capture first or composer esc stops the run */
      event.preventDefault();
      close();
    };
    const onPress = (event: PointerEvent): void => {
      if (event.target instanceof Node && root.current?.contains(event.target) !== true) {
        close();
      }
    };

    window.addEventListener("keydown", onKey, capture);
    window.addEventListener("pointerdown", onPress);

    return () => {
      window.removeEventListener("keydown", onKey, capture);
      window.removeEventListener("pointerdown", onPress);
    };
  }, [open, close, root, capture]);
}
