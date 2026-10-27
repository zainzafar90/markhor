import { useLayoutEffect, useState, type RefObject } from "react";

type Measured = { scrollWidth: number; clientWidth: number; firstElementChild: Element | null };

/* the wrapper's box stays fixed while cell text grows, so the table is watched too */
export function watchClipped(
  element: Measured & Element,
  onChange: (clipped: boolean) => void,
): () => void {
  const measure = (): void => onChange(element.scrollWidth > element.clientWidth + 1);
  const observer = new ResizeObserver(measure);

  measure();
  observer.observe(element);

  if (element.firstElementChild !== null) {
    observer.observe(element.firstElementChild);
  }

  return () => observer.disconnect();
}

/* true while the table needs a sideways scroll */
export function useClipped(wrap: RefObject<HTMLElement | null>): boolean {
  const [clipped, setClipped] = useState(false);

  useLayoutEffect(() => {
    const element = wrap.current;

    return element === null ? undefined : watchClipped(element, setClipped);
  }, [wrap]);

  return clipped;
}
