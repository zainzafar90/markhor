import { useLayoutEffect, useState, type RefObject } from "react";

/* true while the table needs a sideways scroll */
export function useClipped(wrap: RefObject<HTMLElement | null>): boolean {
  const [clipped, setClipped] = useState(false);

  useLayoutEffect(() => {
    const element = wrap.current;

    if (element === null) {
      return;
    }

    const measure = (): void => setClipped(element.scrollWidth > element.clientWidth + 1);
    const observer = new ResizeObserver(measure);

    measure();
    observer.observe(element);

    return () => observer.disconnect();
  }, [wrap]);

  return clipped;
}
