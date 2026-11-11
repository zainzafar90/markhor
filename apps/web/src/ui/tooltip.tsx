import {
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
  type ReactElement,
  type ReactNode,
} from "react";
import { createPortal } from "react-dom";

import { placeElement, type Side } from "./placement.ts";

const SHOW_DELAY_MS = 350;

/* visual only: triggers carry aria-label and aria-keyshortcuts */
export function Tooltip(props: {
  label: string;
  keycap?: string;
  prefer?: Side;
  children: ReactNode;
}): ReactElement {
  const host = useRef<HTMLSpanElement>(null);
  const tip = useRef<HTMLDivElement>(null);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const [open, setOpen] = useState(false);
  const [armed, setArmed] = useState(false);
  const { prefer } = props;

  function clear(): void {
    if (timer.current !== null) {
      clearTimeout(timer.current);
      timer.current = null;
    }
  }

  function show(): void {
    clear();

    /* menu rows already show their label */
    if (host.current?.closest(".header-action-list")) {
      return;
    }

    setArmed(true);
    timer.current = setTimeout(() => setOpen(true), SHOW_DELAY_MS);
  }

  function hide(): void {
    clear();
    setArmed(false);
    setOpen(false);
  }

  /* WCAG 1.4.13: Escape dismisses, pending or shown */
  useEffect(() => {
    if (!armed) {
      return;
    }

    const onKey = (event: globalThis.KeyboardEvent): void => {
      if (event.key === "Escape") {
        if (timer.current !== null) {
          clearTimeout(timer.current);
          timer.current = null;
        }

        setArmed(false);
        setOpen(false);
      }
    };

    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [armed]);

  useEffect(
    () => () => {
      if (timer.current !== null) {
        clearTimeout(timer.current);
      }
    },
    [],
  );

  useLayoutEffect(() => {
    if (open && tip.current && host.current) {
      placeElement(tip.current, host.current, { align: "center", prefer, gap: 6 });
    }
  }, [open, prefer]);

  return (
    <span
      ref={host}
      className="tip-host"
      onPointerEnter={(event) => {
        /* a tap must not leave a tip behind */
        if (event.pointerType !== "touch") {
          show();
        }
      }}
      onPointerLeave={hide}
      onPointerDown={hide}
      onFocus={(event) => {
        if (event.target.matches(":focus-visible")) {
          show();
        }
      }}
      onBlur={hide}
    >
      {props.children}
      {open &&
        createPortal(
          <div ref={tip} className="tip" aria-hidden="true">
            {props.label}
            {props.keycap && <kbd className="tip-key">{props.keycap}</kbd>}
          </div>,
          document.body,
        )}
    </span>
  );
}
