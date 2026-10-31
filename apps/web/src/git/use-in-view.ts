import { useEffect, useState, type RefObject } from "react";

const NEAR_PX = 300;

/* always true where IntersectionObserver is missing */
export function useInView(ref: RefObject<Element | null>): boolean {
  const supported = typeof IntersectionObserver === "function";
  const [near, setNear] = useState(!supported);

  useEffect(() => {
    const element = ref.current;

    if (element === null || !supported) {
      return undefined;
    }

    const observer = new IntersectionObserver(
      (entries) => setNear(entries.at(-1)?.isIntersecting ?? false),
      { rootMargin: `${NEAR_PX}px 0px` },
    );

    observer.observe(element);

    return () => observer.disconnect();
  }, [ref, supported]);

  return near;
}
