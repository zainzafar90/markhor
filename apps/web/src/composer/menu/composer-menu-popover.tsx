import { useLayoutEffect, useRef, type ReactElement, type RefObject } from "react";

import { useFollowAnchor } from "../../ui/menu-follow-anchor.ts";
import { placeElement } from "../../ui/placement.ts";
import type { ComposerMenu } from "./use-composer-menu.ts";

/* sits above the box at its width; tap keeps focus */
function place(element: HTMLElement, anchor: HTMLElement): void {
  element.style.width = `${anchor.offsetWidth}px`;
  placeElement(element, anchor, { align: "start", prefer: "above", gap: 6 });
}

export function ComposerMenuPopover(props: {
  menu: ComposerMenu;
  anchor: RefObject<HTMLElement | null>;
}): ReactElement {
  const { menu, anchor } = props;
  const element = useRef<HTMLDivElement>(null);
  const list = useRef<HTMLDivElement>(null);

  useFollowAnchor(element, anchor, "start", menu.close);

  /* every render: rows change its height */
  useLayoutEffect(() => {
    const popover = element.current;

    if (!popover || !anchor.current) {
      return;
    }

    if (!popover.matches(":popover-open") && typeof popover.showPopover === "function") {
      popover.showPopover();
    }

    place(popover, anchor.current);
  });

  useLayoutEffect(() => {
    list.current?.children[menu.active]?.scrollIntoView({ block: "nearest" });
  }, [menu.active]);

  return (
    <div
      ref={element}
      className="composer-menu"
      popover="manual"
      data-waiting={menu.waiting || undefined}
    >
      <div
        ref={list}
        role="listbox"
        id={menu.listId}
        aria-label={menu.title}
        data-query={menu.query}
      >
        {menu.options.map((option, index) => (
          <div
            key={option.key}
            id={menu.optionId(index)}
            role="option"
            aria-selected={index === menu.active}
            className="composer-menu-row"
            onPointerDown={(event) => event.preventDefault()}
            onClick={() => menu.pick(index)}
          >
            <span className="composer-menu-label">{option.label}</span>
            {option.detail !== null && (
              <span className="composer-menu-detail">{option.detail}</span>
            )}
            {option.tag !== null && <span className="composer-menu-tag">{option.tag}</span>}
          </div>
        ))}
      </div>
      {menu.note !== null && (
        <p className="composer-menu-note" role="status">
          {menu.note}
        </p>
      )}
    </div>
  );
}
