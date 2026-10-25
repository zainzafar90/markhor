import { useEffect, useState, type PointerEvent, type RefObject } from "react";

export type TapReveal = {
  open: boolean;
  /* touch only; a mouse reveals by hover */
  onBubblePointerUp(event: PointerEvent): void;
};

/* a tap on the bubble shows the row; a tap elsewhere hides it */
export function useTapReveal(message: RefObject<HTMLElement | null>): TapReveal {
  const [open, setOpen] = useState(false);

  useEffect(() => {
    if (!open) {
      return;
    }

    const close = (event: globalThis.PointerEvent): void => {
      if (event.target instanceof Node && !message.current?.contains(event.target)) {
        setOpen(false);
      }
    };

    document.addEventListener("pointerdown", close);

    return () => document.removeEventListener("pointerdown", close);
  }, [open, message]);

  return {
    open,
    onBubblePointerUp(event) {
      if (event.pointerType === "touch") {
        setOpen((shown) => !shown);
      }
    },
  };
}
