import { useEffect, useRef, type RefObject } from "react";

/* set after commit, for handlers */
export function useLatest<T>(value: T): RefObject<T> {
  const held = useRef(value);

  useEffect(() => {
    held.current = value;
  });

  return held;
}
