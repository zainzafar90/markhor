import { useCallback, useEffect, useRef } from "react";

export function useScrollToActive(activeId: string | undefined, activeIndex: number): () => void {
  const wanted = useRef(true);

  useEffect(() => {
    const active = activeId ? document.getElementById(activeId) : null;

    if (!wanted.current || !active) {
      return;
    }

    wanted.current = false;

    /* first row brings its section label */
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
