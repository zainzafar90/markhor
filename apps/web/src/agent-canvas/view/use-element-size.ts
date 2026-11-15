import { useLayoutEffect, useState, type RefObject } from "react";

import type { Size } from "./canvas-zoom.ts";

const NONE: Size = { width: 0, height: 0 };

/* whole pixels: sub-pixel noise must not rerender */
export function useElementSize(ref: RefObject<HTMLElement | null>): Size {
  const [size, setSize] = useState<Size>(NONE);

  useLayoutEffect(() => {
    const element = ref.current;

    if (element === null) {
      return undefined;
    }

    const measure = (): void => {
      const next = { width: element.clientWidth, height: element.clientHeight };

      setSize((prev) => (prev.width === next.width && prev.height === next.height ? prev : next));
    };
    const resized = new ResizeObserver(measure);

    measure();
    resized.observe(element);

    return () => resized.disconnect();
  }, [ref]);

  return size;
}
