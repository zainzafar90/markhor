import { useEffect, useRef, useState, type ReactElement, type ReactNode } from "react";

import { isRovingKey, rovingIndex } from "../ui/roving-keys.ts";
import "./pane-header-overflow.css";

export function HeaderOverflow(props: { children: ReactNode }): ReactElement {
  const root = useRef<HTMLDetailsElement>(null);
  const trigger = useRef<HTMLElement>(null);
  const [open, setOpen] = useState(false);
  /* a chosen action hides the menu without unmounting its dialog */
  const [picked, setPicked] = useState(false);

  useEffect(() => {
    if (!open) {
      return;
    }

    const away = (event: PointerEvent): void => {
      if (event.target instanceof Node && !root.current?.contains(event.target)) {
        setOpen(false);
      }
    };

    document.addEventListener("pointerdown", away);

    return () => document.removeEventListener("pointerdown", away);
  }, [open]);

  return (
    <details
      ref={root}
      className="header-overflow"
      data-picked={picked || undefined}
      open={open}
      onToggle={(event) => {
        /* a nested dialog's toggle must not reset the menu */
        if (event.target !== event.currentTarget) {
          return;
        }

        setOpen(event.currentTarget.open);
        setPicked(false);
      }}
      onClick={(event) => {
        if (!(event.target instanceof Element)) {
          return;
        }

        if (event.target.closest(".header-action-list button")) {
          setPicked(true);
        } else if (picked && event.target.closest("summary")) {
          /* still open but hidden: the next press shows it again */
          event.preventDefault();
          setPicked(false);
        }
      }}
      onKeyDown={(event) => {
        if (event.target instanceof Element && event.target.closest("dialog")) {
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
      <div className="header-action-list" role="group" aria-label="Chat actions">
        {props.children}
      </div>
    </details>
  );
}
