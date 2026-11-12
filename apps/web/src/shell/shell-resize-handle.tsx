import { useLayoutEffect, useRef, useState, type ReactElement } from "react";

import { shellResizeWidth } from "./shell-resize.ts";
import "./shell-resize-handle.css";

type ResizeKind = "sidebar" | "panel";

/* floor: declared minimum, before squeezing */
type Range = { minimum: number; maximum: number; value: number; floor: number };

function pixels(style: CSSStyleDeclaration, name: string): number {
  return Number.parseFloat(style.getPropertyValue(name)) || 0;
}

function rangeOf(handle: HTMLElement, kind: ResizeKind): Range | null {
  const app = handle.closest<HTMLElement>(".app");
  const parent = handle.parentElement;

  if (!app || !parent || handle.offsetWidth === 0) {
    return null;
  }

  const style = getComputedStyle(app);
  const sidebar = app.querySelector<HTMLElement>(".sidebar-wrap");
  const minimum = pixels(style, `--shell-${kind}-min`);
  const maximum = pixels(style, `--shell-${kind}-max`);
  const rail = pixels(style, "--rail-width");
  const reserve =
    kind === "sidebar" ? pixels(style, "--shell-pane-reserve") : (sidebar?.offsetWidth ?? 0);
  const other = reserve + (kind === "sidebar" ? rail : 0);
  const available =
    app.clientWidth - pixels(style, "padding-left") - pixels(style, "padding-right");
  const limit = shellResizeWidth(
    maximum,
    minimum,
    maximum,
    available,
    pixels(style, "--chat-floor"),
    other,
  );
  const parentStyle = getComputedStyle(parent);
  const margin = pixels(parentStyle, "margin-left") + pixels(parentStyle, "margin-right");
  const value = parent.getBoundingClientRect().width + margin - (kind === "sidebar" ? rail : 0);

  return {
    minimum: Math.min(minimum, limit),
    maximum: limit,
    value: Math.round(value),
    floor: minimum,
  };
}

export function ShellResizeHandle(props: { kind: ResizeKind }): ReactElement {
  const ref = useRef<HTMLDivElement>(null);
  const drag = useRef<{ x: number; width: number } | null>(null);
  const [range, setRange] = useState<Range>({ minimum: 0, maximum: 0, value: 0, floor: 0 });
  const { kind } = props;

  useLayoutEffect(() => {
    const handle = ref.current;
    const app = handle?.closest(".app");

    if (!handle || !app) {
      return;
    }

    const measure = (): void => {
      const next = rangeOf(handle, kind);

      if (next) {
        setRange(next);
      }
    };
    const observer = new ResizeObserver(measure);
    const changes = new MutationObserver(measure);

    observer.observe(app);
    changes.observe(app, { attributes: true, attributeFilter: ["data-pane"] });

    if (handle.parentElement) {
      observer.observe(handle.parentElement);
    }

    measure();

    return () => {
      observer.disconnect();
      changes.disconnect();
    };
  }, [kind]);

  function resize(wanted: number): void {
    const handle = ref.current;
    const app = handle?.closest<HTMLElement>(".app");
    const bounds = handle && rangeOf(handle, kind);

    if (!app || !bounds) {
      return;
    }

    const width = Math.max(bounds.minimum, Math.min(bounds.maximum, wanted));
    const pane = app.dataset.pane === "panel" ? "panel" : "diff";
    const target = kind === "sidebar" ? "sidebar" : pane;

    /* a squeezed width must not outlive the squeeze */
    app.style.setProperty(`--shell-${target}-preferred`, `${Math.max(width, bounds.floor)}px`);
    setRange({ ...bounds, value: width });
  }

  return (
    <div
      ref={ref}
      className={`shell-resize shell-resize-${kind}`}
      role="separator"
      tabIndex={0}
      aria-label={kind === "sidebar" ? "Resize conversations" : "Resize panel"}
      aria-orientation="vertical"
      aria-valuemin={range.minimum}
      aria-valuemax={range.maximum}
      aria-valuenow={range.value}
      onPointerDown={(event) => {
        if (event.button !== 0) {
          return;
        }

        event.preventDefault();
        event.currentTarget.focus();
        event.currentTarget.setPointerCapture(event.pointerId);
        drag.current = { x: event.clientX, width: range.value };
      }}
      onPointerMove={(event) => {
        if (!drag.current) {
          return;
        }

        const delta = event.clientX - drag.current.x;

        resize(drag.current.width + (kind === "sidebar" ? delta : -delta));
      }}
      onLostPointerCapture={() => {
        drag.current = null;
      }}
      onPointerUp={(event) => {
        if (event.currentTarget.hasPointerCapture(event.pointerId)) {
          event.currentTarget.releasePointerCapture(event.pointerId);
        }
      }}
      onKeyDown={(event) => {
        if (event.key === "Home" || event.key === "End") {
          event.preventDefault();
          resize(event.key === "Home" ? range.minimum : range.maximum);

          return;
        }

        if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") {
          return;
        }

        event.preventDefault();

        const direction = event.key === "ArrowRight" ? 1 : -1;

        resize(range.value + direction * (kind === "sidebar" ? 10 : -10));
      }}
    />
  );
}
