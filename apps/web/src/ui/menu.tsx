import {
  useEffect,
  useLayoutEffect,
  useRef,
  type KeyboardEvent,
  type ReactElement,
  type RefObject,
} from "react";

import { placeElement, type Align } from "./placement.ts";
import { isRovingKey, rovingIndex, typeaheadIndex } from "./roving-keys.ts";

export type MenuItem = {
  label: string;
  run(): void;
  hint?: string;
  danger?: boolean;
  disabled?: boolean;
};

function useCloseOnScroll(
  menu: RefObject<HTMLElement | null>,
  onClose: (refocus: boolean) => void,
): void {
  useEffect(() => {
    function away(event: Event): void {
      if (!(event.target instanceof Node) || !menu.current?.contains(event.target)) {
        onClose(false);
      }
    }

    window.addEventListener("scroll", away, true);
    window.addEventListener("resize", away);

    return () => {
      window.removeEventListener("scroll", away, true);
      window.removeEventListener("resize", away);
    };
  }, [menu, onClose]);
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

  useCloseOnScroll(menu, props.onClose);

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
          role="menuitem"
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
