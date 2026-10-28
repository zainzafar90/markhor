import type { MouseEvent, RefObject } from "react";

/* a click on the box's chrome focuses the text */
export function focusOnChrome(
  event: MouseEvent<HTMLFormElement>,
  input: RefObject<HTMLTextAreaElement | null>,
): void {
  const target = event.target instanceof Element ? event.target : null;

  if (target && !target.closest("button, a, input, textarea, select, label, [role], [tabindex]")) {
    event.preventDefault();
    input.current?.focus();
  }
}
