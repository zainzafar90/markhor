import { useEffect, useRef, useState, type RefObject } from "react";

import type { Size } from "./lightbox-fit.ts";

function viewportSize(): Size {
  return { width: window.innerWidth, height: window.innerHeight };
}

/* native dialog: focus trap, inert page, Escape */
export function useLightboxFrame(): {
  dialog: RefObject<HTMLDialogElement | null>;
  viewport: Size;
} {
  const dialog = useRef<HTMLDialogElement>(null);
  const [viewport, setViewport] = useState(viewportSize);

  useEffect(() => {
    const element = dialog.current;
    const trigger = document.activeElement;
    const overflow = document.body.style.overflow;

    element?.showModal();
    element?.focus({ preventScroll: true });
    document.body.style.overflow = "hidden";

    return () => {
      element?.close();
      document.body.style.overflow = overflow;

      if (trigger instanceof HTMLElement && trigger.isConnected) {
        trigger.focus({ preventScroll: true });
      }
    };
  }, []);

  useEffect(() => {
    const onResize = (): void => setViewport(viewportSize());

    window.addEventListener("resize", onResize);
    return () => window.removeEventListener("resize", onResize);
  }, []);

  return { dialog, viewport };
}
