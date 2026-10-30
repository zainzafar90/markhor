import { follow, type Point, type Pointer } from "./hero-pointer.ts";

export type PointerTrack = {
  step(dt: number): Pointer | null;
  stop(): void;
};

/* mouse and pen only; touch has no hover */
export function trackPointer(box: HTMLElement): PointerTrack {
  let target: Point | null = null;
  let seen = false;
  let light: Pointer | null = null;

  function move(event: PointerEvent): void {
    if (event.pointerType === "touch") {
      return;
    }

    const rect = box.getBoundingClientRect();

    target = { x: event.clientX - rect.left, y: event.clientY - rect.top };
    seen = true;
  }

  function leave(): void {
    seen = false;
  }

  window.addEventListener("pointermove", move, { passive: true });
  document.documentElement.addEventListener("pointerleave", leave);
  window.addEventListener("blur", leave);

  return {
    step(dt) {
      if (target === null) {
        return null;
      }

      light = follow(light ?? { ...target, a: 0 }, target, seen, dt);

      return light;
    },
    stop() {
      window.removeEventListener("pointermove", move);
      document.documentElement.removeEventListener("pointerleave", leave);
      window.removeEventListener("blur", leave);
    },
  };
}
