import type { KeyboardEvent, ReactElement } from "react";

export type MenuItem = { label: string; run(): void; hint?: string };

function moveFocus(event: KeyboardEvent<HTMLDivElement>, step: number): void {
  const items = [...event.currentTarget.querySelectorAll<HTMLButtonElement>("[role=menuitem]")];
  const index = items.findIndex((item) => item === document.activeElement);

  items.at((index + step) % items.length)?.focus();
}

/* closes on Escape or when focus leaves */
export function SidebarMenu(props: {
  label: string;
  items: readonly MenuItem[];
  onClose(refocus: boolean): void;
}): ReactElement {
  return (
    <div
      className="row-menu"
      role="menu"
      aria-label={props.label}
      onKeyDown={(event) => {
        if (event.key === "Escape") {
          event.preventDefault();
          event.stopPropagation();
          props.onClose(true);
        }

        if (event.key === "ArrowDown" || event.key === "ArrowUp") {
          event.preventDefault();
          moveFocus(event, event.key === "ArrowDown" ? 1 : -1);
        }
      }}
      onBlur={(event) => {
        if (!event.currentTarget.contains(event.relatedTarget)) {
          props.onClose(false);
        }
      }}
    >
      {props.items.map((item, index) => (
        <button
          key={item.label}
          type="button"
          role="menuitem"
          className="row-menu-item"
          autoFocus={index === 0}
          onClick={() => {
            props.onClose(false);
            item.run();
          }}
        >
          <span>{item.label}</span>
          {item.hint && <span className="row-menu-hint">{item.hint}</span>}
        </button>
      ))}
    </div>
  );
}
