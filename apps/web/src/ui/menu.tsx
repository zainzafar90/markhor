import {
  useLayoutEffect,
  useRef,
  type KeyboardEvent,
  type ReactElement,
  type RefObject,
} from "react";

import { useFollowAnchor } from "./menu-follow-anchor.ts";
import { MenuRow, pickedAction, type MenuRowItem } from "./menu-row.tsx";
import { placeElement, type Align } from "./placement.ts";
import { isRovingKey, rovingIndex, typeaheadIndex } from "./roving-keys.ts";
import { useMenuExit } from "./use-menu-exit.ts";

/* id: stable across label changes; checked set: a radio row */
export type MenuItem = MenuRowItem;

function focused(each: HTMLButtonElement | null): boolean {
  return each === document.activeElement;
}

/* top layer via popover; roving focus, typeahead, Escape */
export function Menu(props: {
  label: string;
  items: readonly MenuItem[];
  anchor: RefObject<HTMLElement | null>;
  align?: Align;
  /* a form field's menu is as wide as the field */
  matchAnchor?: boolean;
  onClose(refocus: boolean): void;
}): ReactElement {
  const menu = useRef<HTMLDivElement>(null);
  const buttons = useRef<(HTMLButtonElement | null)[]>([]);
  const toggles = useRef<(HTMLButtonElement | null)[]>([]);
  const { items, anchor, align = "end", matchAnchor = false, onClose } = props;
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

    if (matchAnchor) {
      element.style.minWidth = `${anchor.current.offsetWidth}px`;
    }

    placeElement(element, anchor.current, { align });

    const enabled = buttons.current.filter(
      (button) => button?.getAttribute("aria-disabled") !== "true",
    );
    const checked = enabled.find((button) => button?.getAttribute("aria-checked") === "true");

    const start = checked ?? enabled[0];

    start?.focus({ preventScroll: true });
    start?.scrollIntoView({ block: "nearest" });
  }, [anchor, align, matchAnchor]);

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
    const onToggle = toggles.current.findIndex(focused);
    const current = onToggle >= 0 ? onToggle : buttons.current.findIndex(focused);
    const side = event.key === "ArrowRight" ? toggles.current[current] : null;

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

    /* left and right move between a row and its toggle */
    if (side || (onToggle >= 0 && event.key === "ArrowLeft")) {
      event.preventDefault();
      (side ?? buttons.current[current])?.focus();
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
        <MenuRow
          key={item.id}
          item={item}
          bindButton={(node) => {
            buttons.current[index] = node;
          }}
          bindToggle={(node) => {
            toggles.current[index] = node;
          }}
          onFocus={() => {
            focusedId.current = item.id;
          }}
          onPick={(shift) => {
            if (item.disabled || closing.current) {
              return;
            }

            close(false);
            pickedAction(item, shift)();
          }}
        />
      ))}
    </div>
  );
}
