import { useEffect, useState, type RefObject } from "react";

import { actionsVisible } from "./message-row-visibility.ts";

function coarsePointer(): boolean {
  return typeof matchMedia === "function" && matchMedia("(pointer: coarse)").matches;
}

/* hover and focus come from the message */
export function useRowActionsVisible(
  row: RefObject<HTMLElement | null>,
  flags: { newest: boolean; revealed: boolean; menuOpen: boolean },
): boolean {
  const [hover, setHover] = useState(false);
  const [focus, setFocus] = useState(false);
  const [touch] = useState(coarsePointer);

  useEffect(() => {
    const message = row.current?.closest(".user-message");

    if (!message) {
      return;
    }

    const enter = (event: Event): void => {
      setHover((event as PointerEvent).pointerType !== "touch");
    };
    const leave = (): void => setHover(false);
    const focusIn = (event: Event): void => {
      setFocus(event.target instanceof Element && event.target.matches(":focus-visible"));
    };
    const focusOut = (event: Event): void => {
      const next = (event as FocusEvent).relatedTarget;

      if (!(next instanceof Node) || !message.contains(next)) {
        setFocus(false);
      }
    };

    message.addEventListener("pointerenter", enter);
    message.addEventListener("pointerleave", leave);
    message.addEventListener("focusin", focusIn);
    message.addEventListener("focusout", focusOut);

    return () => {
      message.removeEventListener("pointerenter", enter);
      message.removeEventListener("pointerleave", leave);
      message.removeEventListener("focusin", focusIn);
      message.removeEventListener("focusout", focusOut);
    };
  }, [row]);

  return actionsVisible({ hover, focus, touch, ...flags });
}
