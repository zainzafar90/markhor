import { useLayoutEffect, useRef, type ReactElement, type RefObject } from "react";
import { createPortal } from "react-dom";

import type { MirrorParts } from "./dictation-mirror.ts";

const COPIED = [
  "font",
  "letterSpacing",
  "wordSpacing",
  "tabSize",
  "padding",
  "minHeight",
  "maxHeight",
] as const;

/* same wrap as the box, or words jump */
function matchBox(mirror: HTMLElement, box: HTMLTextAreaElement): void {
  const style = getComputedStyle(box);

  for (const name of COPIED) {
    mirror.style[name] = style[name];
  }

  const bar = box.offsetWidth - box.clientWidth;

  mirror.style.paddingRight = `calc(${style.paddingRight} + ${bar}px)`;
}

function keepGhostInView(mirror: HTMLElement): void {
  const ghost = mirror.querySelector<HTMLElement>(".dictation-ghost");

  if (ghost !== null) {
    mirror.scrollTop = Math.max(0, ghost.offsetTop + ghost.offsetHeight - mirror.clientHeight);
  }
}

/* partial words at the caret */
export function DictationMirror(props: {
  input: RefObject<HTMLTextAreaElement | null>;
  parts: MirrorParts | null;
}): ReactElement | null {
  const box = props.input.current;
  const field = box?.parentElement ?? null;
  const mirror = useRef<HTMLDivElement>(null);
  const active = props.parts !== null && field !== null;

  useLayoutEffect(() => {
    if (!field) {
      return;
    }

    if (active) {
      field.setAttribute("data-dictating", "");
    }

    return () => {
      field.removeAttribute("data-dictating");
    };
  }, [field, active]);

  useLayoutEffect(() => {
    if (mirror.current && box) {
      matchBox(mirror.current, box);
      keepGhostInView(mirror.current);
    }
  });

  if (!props.parts || !field) {
    return null;
  }

  const { before, ghost, after } = props.parts;

  return createPortal(
    <div ref={mirror} className="dictation-mirror" aria-hidden="true">
      {before}
      <span className="dictation-ghost">{ghost}</span>
      {after}
    </div>,
    field,
  );
}
