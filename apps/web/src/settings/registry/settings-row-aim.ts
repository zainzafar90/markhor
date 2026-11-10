import { useEffect, type RefObject } from "react";

let aimed: string | null = null;
const listeners = new Set<() => void>();

function notify(): void {
  listeners.forEach((listener) => listener());
}

export function aimAtRow(anchor: string): void {
  aimed = anchor;
  notify();
}

export function clearRowAim(): void {
  aimed = null;
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);

  return () => listeners.delete(listener);
}

export function takeRowAim(anchor: string): boolean {
  if (aimed !== anchor) {
    return false;
  }

  aimed = null;

  return true;
}

export const ROW_ID_PREFIX = "setting-";

export function useRowAim(anchor: string, row: RefObject<HTMLElement | null>): void {
  useEffect(() => {
    function reveal(): void {
      const element = row.current;

      if (element !== null && takeRowAim(anchor)) {
        element.scrollIntoView({ block: "center" });
        element.setAttribute("data-aimed", "true");
      }
    }

    reveal();

    return subscribe(reveal);
  }, [anchor, row]);
}
