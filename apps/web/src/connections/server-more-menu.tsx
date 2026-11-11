import { useRef, useState, type ReactElement } from "react";

import { Menu, type MenuItem } from "../ui/menu.tsx";
import { MoreIcon } from "../ui/icons.tsx";
import { Tooltip } from "../ui/tooltip.tsx";

/* IconButton cannot anchor a menu, so this owns the ref */
export function ServerMoreMenu(props: { label: string; items: readonly MenuItem[] }): ReactElement {
  const anchor = useRef<HTMLButtonElement>(null);
  const [open, setOpen] = useState(false);

  return (
    <>
      <Tooltip label={props.label}>
        <button
          ref={anchor}
          type="button"
          className="icon-button"
          aria-label={props.label}
          aria-haspopup="menu"
          aria-expanded={open}
          onClick={() => setOpen(true)}
        >
          <MoreIcon />
        </button>
      </Tooltip>
      {open && (
        <Menu
          label={props.label}
          items={props.items}
          anchor={anchor}
          onClose={(refocus) => {
            setOpen(false);

            if (refocus) {
              anchor.current?.focus();
            }
          }}
        />
      )}
    </>
  );
}
