import { useEffect, useLayoutEffect, useRef, type RefObject } from "react";

import { shellEscape, sheetFocusIndex } from "./shell-focus.ts";

const PANEL_TOGGLE = '.pane-header [aria-label="Session panel"]';
const CONTROLS = "button, a[href], input, select, textarea, [tabindex]";

/* closing returns contained focus to the header toggle */
export function usePaneFocus(
  pane: string,
  conversationId: string,
  close: () => void,
  handoff = false,
): RefObject<HTMLDivElement | null> {
  const root = useRef<HTMLDivElement>(null);

  useLayoutEffect(() => {
    const node = root.current;
    let focused = node?.contains(document.activeElement) ?? false;
    const onFocus = (): void => {
      focused = node?.contains(document.activeElement) ?? false;
    };

    document.addEventListener("focusin", onFocus);

    return () => {
      document.removeEventListener("focusin", onFocus);

      if (
        !focused ||
        !(node?.contains(document.activeElement) || document.activeElement === document.body)
      ) {
        return;
      }

      if (!handoff) {
        document.querySelector<HTMLElement>(PANEL_TOGGLE)?.focus();
        return;
      }

      /* loading sheet: focus moves into the real pane */
      queueMicrotask(() =>
        (
          document.querySelector<HTMLElement>(".right-pane .sheet-backdrop") ??
          document.querySelector<HTMLElement>(PANEL_TOGGLE)
        )?.focus(),
      );
    };
    /* oxlint-disable-next-line react/exhaustive-effect-dependencies -- rerun on pane or chat change */
  }, [pane, conversationId, handoff]);

  useEffect(() => {
    const onKey = (event: KeyboardEvent): void => {
      const node = root.current;
      const backdrop = node?.querySelector<HTMLElement>(".sheet-backdrop");

      if (
        !node ||
        !backdrop ||
        backdrop.offsetWidth === 0 ||
        node.inert ||
        document.querySelector("dialog[open]")
      ) {
        return;
      }

      /* escape closes a sheet, never a column */
      if (shellEscape(event, false)) {
        event.preventDefault();
        close();
        return;
      }

      if (event.key !== "Tab" || event.defaultPrevented) {
        return;
      }

      const controls = [...node.querySelectorAll<HTMLElement>(CONTROLS)].filter(
        (control) =>
          control.tabIndex >= 0 &&
          !control.matches(":disabled, [inert] *") &&
          control.getClientRects().length > 0 &&
          getComputedStyle(control).visibility !== "hidden",
      );
      const index = sheetFocusIndex(
        controls.indexOf(document.activeElement as HTMLElement),
        controls.length,
        event.shiftKey,
      );

      if (index !== null) {
        event.preventDefault();
        controls[index]?.focus();
      }
    };

    window.addEventListener("keydown", onKey);

    return () => window.removeEventListener("keydown", onKey);
  }, [close]);

  return root;
}
