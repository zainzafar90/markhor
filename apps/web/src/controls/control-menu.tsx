import { useRef, useState, type ReactElement, type ReactNode } from "react";

import { CaretIcon } from "../art/icon.tsx";
import { Menu, type MenuItem } from "../ui/menu.tsx";

export function ControlMenu(props: {
  id?: string;
  label: string;
  shown: string;
  spoken?: string;
  items: readonly MenuItem[];
  busy: boolean;
  title?: string;
  onWanted?(): void;
  icon?: ReactNode;
  /* a shortcut may open it from outside */
  open?: boolean;
  onOpenChange?(open: boolean): void;
}): ReactElement {
  const trigger = useRef<HTMLButtonElement>(null);
  const [inner, setInner] = useState(false);
  const open = props.open ?? inner;
  const setOpen = props.onOpenChange ?? setInner;

  const items = props.items.map((item) => ({
    ...item,
    run: () => {
      item.run();
      trigger.current?.focus();
    },
  }));

  return (
    <>
      <button
        ref={trigger}
        id={props.id}
        type="button"
        className="control-trigger"
        aria-haspopup="menu"
        aria-expanded={open}
        aria-busy={props.busy || undefined}
        aria-label={`${props.label}: ${props.spoken ?? props.shown}. Change ${props.label.toLowerCase()}`}
        title={props.title ?? `${props.label}: ${props.shown}`}
        onPointerEnter={props.onWanted}
        onFocus={props.onWanted}
        onClick={() => {
          props.onWanted?.();
          setOpen(true);
        }}
      >
        {props.icon && <span className="control-icon">{props.icon}</span>}
        <span className="model-trigger-label">{props.shown}</span>
        <CaretIcon size={11} />
      </button>
      {open && (
        <Menu
          label={props.label}
          items={items}
          anchor={trigger}
          align="start"
          onClose={(refocus) => {
            setOpen(false);

            if (refocus) {
              trigger.current?.focus();
            }
          }}
        />
      )}
    </>
  );
}
