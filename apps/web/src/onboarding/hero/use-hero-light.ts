import { useEffect, type RefObject } from "react";

import { glareAt } from "../field/field-light.ts";
import { fieldAnimates } from "../field/field-loop.ts";
import { trackPointer } from "../field/field-pointer.ts";
import { REST_SPEC, specOf, tiltOf, type Box } from "./hero-tilt.ts";

const REDUCED = "(prefers-reduced-motion: reduce)";

const MAX_STEP = 0.1;

export type LightTargets = {
  box: RefObject<HTMLDivElement | null>;
  spec: RefObject<SVGCircleElement | null>;
  glint: RefObject<SVGRectElement | null>;
};

function paintRest(targets: LightTargets, view: Box): void {
  targets.box.current?.style.removeProperty("transform");
  targets.spec.current?.setAttribute("cx", String(REST_SPEC.x * view.w));
  targets.spec.current?.setAttribute("cy", String(REST_SPEC.y * view.h));
  targets.spec.current?.setAttribute("opacity", String(REST_SPEC.a));
  targets.glint.current?.setAttribute("opacity", "0");
}

/* tilt, pointer highlight and glint; still when reduced, hidden or touch */
export function useHeroLight(targets: LightTargets, view: Box): void {
  useEffect(() => {
    const box = targets.box.current;

    if (box === null) {
      return;
    }

    const media = window.matchMedia(REDUCED);
    const pointer = trackPointer(box);
    let seconds = 0;
    let last: number | null = null;
    let frame = 0;

    function tick(now: number): void {
      const dt = last === null ? 0 : Math.min(MAX_STEP, (now - last) / 1000);
      const size = { w: box?.clientWidth ?? 0, h: box?.clientHeight ?? 0 };
      const light = pointer.step(dt);
      const tilt = tiltOf(light, size);
      const spec = specOf(light, size);
      const band = glareAt(seconds, view.w, view.h);

      seconds += dt;
      last = now;
      box?.style.setProperty(
        "transform",
        `perspective(900px) rotateX(${tilt.x.toFixed(3)}deg) rotateY(${tilt.y.toFixed(3)}deg)`,
      );
      targets.spec.current?.setAttribute("cx", String(spec.x * view.w));
      targets.spec.current?.setAttribute("cy", String(spec.y * view.h));
      targets.spec.current?.setAttribute("opacity", spec.a.toFixed(3));
      targets.glint.current?.setAttribute("opacity", band === null ? "0" : "1");
      targets.glint.current?.setAttribute(
        "transform",
        `translate(${(band ?? 0).toFixed(1)} 0) skewX(-29)`,
      );
      frame = requestAnimationFrame(tick);
    }

    function sync(): void {
      cancelAnimationFrame(frame);
      last = null;

      if (
        fieldAnimates({
          hidden: document.hidden,
          focused: document.hasFocus(),
          reducedMotion: media.matches,
        })
      ) {
        frame = requestAnimationFrame(tick);
        return;
      }

      paintRest(targets, view);
    }

    media.addEventListener("change", sync);
    document.addEventListener("visibilitychange", sync);
    window.addEventListener("blur", sync);
    window.addEventListener("focus", sync);
    sync();

    return () => {
      cancelAnimationFrame(frame);
      pointer.stop();
      media.removeEventListener("change", sync);
      document.removeEventListener("visibilitychange", sync);
      window.removeEventListener("blur", sync);
      window.removeEventListener("focus", sync);
    };
  }, [targets, view]);
}
