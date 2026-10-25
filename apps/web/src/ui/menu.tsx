import {
  useEffect,
  useLayoutEffect,
  useRef,
  type KeyboardEvent,
  type ReactElement,
  type RefObject,
} from "react";

import {
  isOnScreen,
  placeElement,
  rectOf,
  scrollMovesAnchor,
  viewportSize,
  type Align,
} from "./placement.ts";
import { isRovingKey, rovingIndex, typeaheadIndex } from "./roving-keys.ts";

export type MenuItem = {
  label: string;
  run(): void;
  hint?: string;
  danger?: boolean;
  disabled?: boolean;
  /* set: a radio row, checked or not */
  checked?: boolean;
};

/* unrelated scrolling (a streaming transcript) is ignored */
function useFollowAnchor(
  menu: RefObject<HTMLElement | null>,
  anchor: RefObject<HTMLElement | null>,
  align: Align,
  onClose: (refocus: boolean) => void,
): void {
  useEffect(() => {
    function follow(event: Event): void {
      const element = menu.current;
      const target = anchor.current;
      const scrolled = event.target instanceof Node ? event.target : null;

      if (!element || !target || !scrollMovesAnchor(scrolled, target)) {
        return;
      }

      const clip = scrolled instanceof Element ? rectOf(scrolled) : null;

      if (isOnScreen(rectOf(target), viewportSize(), clip)) {
        placeElement(element, target, { align });
      } else {
        onClose(false);
      }
    }

    window.addEventListener("scroll", follow, true);
    window.addEventListener("resize", follow);

    return () => {
      window.removeEventListener("scroll", follow, true);
      window.removeEventListener("resize", follow);
    };
  }, [menu, anchor, align, onClose]);
}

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
  const { items, anchor, align = "end" } = props;

  useFollowAnchor(menu, anchor, align, props.onClose);

  /* once per open: re-renders must not steal focus */
  const opened = useRef(false);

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

  /* rows arriving late can push it off-screen */
  useLayoutEffect(() => {
    if (menu.current && anchor.current) {
      placeElement(menu.current, anchor.current, { align });
    }
  }, [anchor, align, items.length]);

  function onKeyDown(event: KeyboardEvent<HTMLDivElement>): void {
    const current = buttons.current.findIndex((button) => button === document.activeElement);

    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      props.onClose(true);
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
          props.onClose(false);
        }
      }}
    >
      {items.map((item, index) => (
        <button
          key={item.label}
          ref={(node) => {
            buttons.current[index] = node;
          }}
          type="button"
          role={item.checked === undefined ? "menuitem" : "menuitemradio"}
          aria-checked={item.checked}
          tabIndex={-1}
          className={item.danger ? "menu-item menu-item-danger" : "menu-item"}
          aria-disabled={item.disabled || undefined}
          onClick={() => {
            if (item.disabled) {
              return;
            }

            props.onClose(false);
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
