import { useLayoutEffect, useRef, useState, type ReactElement, type ReactNode } from "react";

import { isRovingKey, rovingIndex } from "../ui/roving-keys.ts";
import { headerActionsOverflow } from "./pane-header-width.ts";
import "./pane-header-overflow.css";

export function HeaderOverflow(props: { desktop: boolean; children: ReactNode }): ReactElement {
  const root = useRef<HTMLDetailsElement>(null);
  const trigger = useRef<HTMLElement>(null);
  const [narrow, setNarrow] = useState(false);
  const [open, setOpen] = useState(false);

  useLayoutEffect(() => {
    const header = root.current?.closest(".pane-header");

    if (!props.desktop || !header) {
      setNarrow(false);
      return;
    }

    const measure = (): void => setNarrow(headerActionsOverflow(header.clientWidth));
    const observer = new ResizeObserver(measure);

    measure();
    observer.observe(header);

    return () => observer.disconnect();
  }, [props.desktop]);

  return (
    <details
      ref={root}
      className="header-overflow"
      data-narrow={narrow || undefined}
      open={!narrow || open}
      onToggle={(event) => setOpen(narrow && event.currentTarget.open)}
      onKeyDown={(event) => {
        if (!narrow || (event.target instanceof Element && event.target.closest("dialog"))) {
          return;
        }

        if (event.key === "Escape") {
          event.preventDefault();
          event.stopPropagation();
          setOpen(false);
          trigger.current?.focus();
          return;
        }

        if (!isRovingKey(event.key)) {
          return;
        }

        event.preventDefault();
        setOpen(true);

        const key = event.key;

        requestAnimationFrame(() => {
          const items = Array.from(
            root.current?.querySelectorAll<HTMLElement>(
              ".header-action-list button, .header-action-list [tabindex='0']",
            ) ?? [],
          );
          const current = items.findIndex((item) => item === document.activeElement);
          const next = rovingIndex(
            key,
            current,
            items.map((item) => item.matches(":disabled")),
          );

          items[next]?.focus();
        });
      }}
    >
      <summary ref={trigger} className="icon-button" aria-label="More chat actions">
        <svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true">
          <circle cx="3" cy="8" r="1.5" fill="currentColor" />
          <circle cx="8" cy="8" r="1.5" fill="currentColor" />
          <circle cx="13" cy="8" r="1.5" fill="currentColor" />
        </svg>
      </summary>
      <div
        className="header-action-list"
        role={narrow ? "group" : undefined}
        aria-label="Chat actions"
      >
        {props.children}
      </div>
    </details>
  );
}
