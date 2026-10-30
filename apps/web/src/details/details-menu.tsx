import { useRef, useState, type ReactElement } from "react";

import { DotsIcon } from "../art/icon.tsx";
import { Menu, type MenuItem } from "../ui/menu.tsx";

/* a section's actions behind one "..." in its heading */
export function DetailsMenu(props: { label: string; items: readonly MenuItem[] }): ReactElement {
  const [open, setOpen] = useState(false);
  const trigger = useRef<HTMLButtonElement>(null);

  return (
    <>
      <button
        ref={trigger}
        type="button"
        className="icon-button details-menu-trigger"
        aria-label={props.label}
        aria-haspopup="menu"
        aria-expanded={open}
        onClick={() => setOpen(true)}
      >
        <DotsIcon size={16} />
      </button>
      {open && (
        <Menu
          label={props.label}
          items={props.items}
          anchor={trigger}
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
