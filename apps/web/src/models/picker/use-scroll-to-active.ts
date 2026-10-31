import { useCallback, useEffect, useRef } from "react";

/* returns the call that asks for the next scroll */
export function useScrollToActive(activeId: string | undefined, activeIndex: number): () => void {
  const wanted = useRef(true);

  useEffect(() => {
    const active = activeId ? document.getElementById(activeId) : null;

    if (!wanted.current || !active) {
      return;
    }

    wanted.current = false;

    /* the first row brings its section label with it */
    if (activeIndex === 0) {
      active.closest(".model-pop-list")?.scrollTo({ top: 0 });
    } else {
      active.scrollIntoView({ block: "nearest" });
    }
  }, [activeId, activeIndex]);

  return useCallback(() => {
    wanted.current = true;
  }, []);
}
