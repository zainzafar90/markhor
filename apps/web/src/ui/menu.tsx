import {
  useLayoutEffect,
  useRef,
  type KeyboardEvent,
  type ReactElement,
  type RefObject,
} from "react";

import { useFollowAnchor } from "./menu-follow-anchor.ts";
import { placeElement, type Align } from "./placement.ts";
import { isRovingKey, rovingIndex, typeaheadIndex } from "./roving-keys.ts";
import { useMenuExit } from "./use-menu-exit.ts";

export type MenuItem = {
  /* stable across label changes: the row's key */
  id: string;
  label: string;
  run(): void;
  hint?: string;
  danger?: boolean;
  disabled?: boolean;
  /* set: a radio row, checked or not */
  checked?: boolean;
};

/* top layer via popover; roving focus, typeahead, Escape */
export function Menu(props: {
  label: string;
  items: readonly MenuItem[];
  anchor: RefObject<HTMLElement | null>;
  align?: Align;
  onClose(refocus: boolean): void;
}): ReactElement {
  const menu = useRef<HTMLDivElement>(null);
  const buttons = useRef<(HTMLButtonElement | null)[]>([]);
  const { items, anchor, align = "end", onClose } = props;
  const { close, closing } = useMenuExit(menu, onClose);

  useFollowAnchor(menu, anchor, align, close);

  /* once per open: re-renders must not steal focus */
  const opened = useRef(false);
  const focusedId = useRef<string | null>(null);

  useLayoutEffect(() => {
    const element = menu.current;

    if (opened.current || !element || !anchor.current) {
      return;
    }

    opened.current = true;

    if (typeof element.showPopover === "function") {
      element.showPopover();
    }

    placeElement(element, anchor.current, { align });
    buttons.current
      .find((button) => button?.getAttribute("aria-disabled") !== "true")
      ?.focus({ preventScroll: true });
  }, [anchor, align]);

  /* late rows: re-place, and refocus a replaced row */
  useLayoutEffect(() => {
    const element = menu.current;
    const active = document.activeElement;

    if (!opened.current || !element || !anchor.current) {
      return;
    }

    placeElement(element, anchor.current, { align });

    if (element.contains(active) || (active !== null && active !== document.body)) {
      return;
    }

    const kept = items.findIndex((item) => item.id === focusedId.current);
    const first = items.findIndex((item) => item.disabled !== true);

    buttons.current[kept >= 0 ? kept : first]?.focus({ preventScroll: true });
  }, [anchor, align, items]);

  function onKeyDown(event: KeyboardEvent<HTMLDivElement>): void {
    const current = buttons.current.findIndex((button) => button === document.activeElement);

    if (closing.current) {
      event.preventDefault();
      return;
    }

    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      close(true);
      return;
    }

    const next = isRovingKey(event.key)
      ? rovingIndex(
          event.key,
          current,
          items.map((item) => item.disabled === true),
        )
      : typeaheadIndex(
          event.key,
          current,
          items.map((item) => item.label),
        );

    if (next >= 0) {
      event.preventDefault();
      buttons.current[next]?.focus();
    }
  }

  return (
    <div
      ref={menu}
      className="menu"
      role="menu"
      aria-label={props.label}
      popover="manual"
      onKeyDown={onKeyDown}
      onBlur={(event) => {
        if (!event.currentTarget.contains(event.relatedTarget)) {
          close(false);
        }
      }}
    >
      {items.map((item, index) => (
        <button
          key={item.id}
          ref={(node) => {
            buttons.current[index] = node;
          }}
          onFocus={() => {
            focusedId.current = item.id;
          }}
          type="button"
          role={item.checked === undefined ? "menuitem" : "menuitemradio"}
          aria-checked={item.checked}
          tabIndex={-1}
          className={item.danger ? "menu-item menu-item-danger" : "menu-item"}
          aria-disabled={item.disabled || undefined}
          onClick={() => {
            if (item.disabled || closing.current) {
              return;
            }

            close(false);
            item.run();
          }}
        >
          <span>{item.label}</span>
          {item.hint && <span className="menu-hint">{item.hint}</span>}
        </button>
      ))}
    </div>
  );
}
