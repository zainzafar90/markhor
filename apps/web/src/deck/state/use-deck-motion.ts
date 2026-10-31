import { useLayoutEffect, useRef, type RefObject } from "react";

type Tops = ReadonlyMap<string, number>;

function token(name: string): string {
  return getComputedStyle(document.documentElement).getPropertyValue(name).trim();
}

function reduced(): boolean {
  return window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}

/* top of each card, relative to the list so scrolling does not count */
function measure(list: HTMLElement): Map<string, number> {
  const origin = list.getBoundingClientRect().top;
  const tops = new Map<string, number>();

  for (const card of list.querySelectorAll<HTMLElement>("[data-slot-key]")) {
    tops.set(card.dataset["slotKey"] ?? "", card.getBoundingClientRect().top - origin);
  }

  return tops;
}

function glide(card: HTMLElement, shift: number): void {
  card.animate([{ transform: `translateY(${shift}px)` }, { transform: "none" }], {
    duration: Number.parseFloat(token("--motion-flip")),
    easing: token("--ease-flip"),
  });
}

function arrive(card: HTMLElement): void {
  card.animate(
    [
      { opacity: 0, transform: "translateY(4px)" },
      { opacity: 1, transform: "none" },
    ],
    { duration: Number.parseFloat(token("--motion-step")), easing: token("--ease-enter") },
  );
}

function play(list: HTMLElement, before: Tops, after: Tops): void {
  for (const card of list.querySelectorAll<HTMLElement>("[data-slot-key]")) {
    const key = card.dataset["slotKey"] ?? "";
    const was = before.get(key);
    const now = after.get(key) ?? 0;

    if (was === undefined) {
      arrive(card);
    } else if (was !== now) {
      glide(card, was - now);
    }
  }
}

/* a reorder glides; a card that was not there fades in; the first paint is still */
export function useDeckMotion(list: RefObject<HTMLElement | null>, order: string): void {
  const last = useRef<{ order: string; tops: Tops } | null>(null);

  useLayoutEffect(() => {
    const node = list.current;

    if (node === null) {
      return;
    }

    const tops = measure(node);
    const before = last.current;

    last.current = { order, tops };

    if (before !== null && before.order !== order && !reduced()) {
      play(node, before.tops, tops);
    }
  });
}
