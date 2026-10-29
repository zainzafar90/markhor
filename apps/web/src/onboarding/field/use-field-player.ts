import { useEffect, type RefObject } from "react";

import { themeStore } from "../../theme/theme-store.ts";
import { buildFrame } from "./field-frame.ts";
import { fieldAnimates, frameDue, type FieldPlay } from "./field-loop.ts";
import { paintField, parseRgb, type Rgb } from "./field-paint.ts";
import { CELL, fieldSpec, HUE_ROLES, type FieldVariant } from "./field-spec.ts";

/* the one frame drawn when motion is not welcome */
const STILL_SECONDS = 4;

const REDUCED = "(prefers-reduced-motion: reduce)";

function coloursOf(canvas: HTMLCanvasElement): Rgb[] {
  return HUE_ROLES.map((role) => {
    canvas.style.color = `var(${role})`;

    return parseRgb(getComputedStyle(canvas).color);
  });
}

function currentPlay(media: MediaQueryList): FieldPlay {
  return {
    hidden: document.hidden,
    focused: document.hasFocus(),
    reducedMotion: media.matches,
  };
}

/* one canvas at one eighth size; the page scales it up and masks it to dots */
export function useFieldPlayer(
  boxRef: RefObject<HTMLDivElement | null>,
  canvasRef: RefObject<HTMLCanvasElement | null>,
  variant: FieldVariant,
): void {
  useEffect(() => {
    const box = boxRef.current;
    const canvas = canvasRef.current;
    const ctx = canvas?.getContext("2d") ?? null;

    if (box === null || canvas === null || ctx === null) {
      return;
    }

    const media = window.matchMedia(REDUCED);
    let spec = fieldSpec(variant, box.clientWidth, box.clientHeight);
    let colours = coloursOf(canvas);
    let seconds = media.matches ? STILL_SECONDS : 0;
    let last: number | null = null;
    let frame = 0;

    function draw(): void {
      if (canvas === null || ctx === null) {
        return;
      }

      if (canvas.width !== spec.cols || canvas.height !== spec.rows) {
        canvas.width = spec.cols;
        canvas.height = spec.rows;
        canvas.style.width = `${spec.cols * CELL}px`;
        canvas.style.height = `${spec.rows * CELL}px`;
      }

      paintField(ctx, spec, buildFrame(spec, seconds), colours);
    }

    function tick(now: number): void {
      if (frameDue(now, last)) {
        seconds += last === null ? 0 : (now - last) / 1000;
        last = now;
        draw();
      }

      frame = requestAnimationFrame(tick);
    }

    function sync(): void {
      cancelAnimationFrame(frame);
      last = null;

      if (fieldAnimates(currentPlay(media))) {
        frame = requestAnimationFrame(tick);
        return;
      }

      draw();
    }

    function resize(): void {
      spec = fieldSpec(variant, box?.clientWidth ?? 0, box?.clientHeight ?? 0);
      draw();
    }

    function recolour(): void {
      colours = canvas ? coloursOf(canvas) : colours;
      draw();
    }

    const observer = new ResizeObserver(resize);
    const unsubscribe = themeStore.subscribe(recolour);

    observer.observe(box);
    media.addEventListener("change", sync);
    document.addEventListener("visibilitychange", sync);
    window.addEventListener("blur", sync);
    window.addEventListener("focus", sync);
    sync();

    return () => {
      cancelAnimationFrame(frame);
      observer.disconnect();
      unsubscribe();
      media.removeEventListener("change", sync);
      document.removeEventListener("visibilitychange", sync);
      window.removeEventListener("blur", sync);
      window.removeEventListener("focus", sync);
    };
  }, [boxRef, canvasRef, variant]);
}
