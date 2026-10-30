import { useRef, useState, type ReactElement, type ReactNode } from "react";

import { DotsIcon } from "../../art/icon.tsx";
import { Menu, type MenuItem } from "../../ui/menu.tsx";

/* a button that opens the app's menu; the label is a word or the dots */
export function SettingsMenu(props: {
  label: string;
  items: readonly MenuItem[];
  children?: ReactNode;
  disabled?: boolean;
}): ReactElement {
  const anchor = useRef<HTMLButtonElement>(null);
  const [open, setOpen] = useState(false);

  return (
    <>
      <button
        ref={anchor}
        type="button"
        className={props.children ? "button small" : "icon-button small"}
        aria-label={props.children ? undefined : props.label}
        aria-haspopup="menu"
        aria-expanded={open}
        disabled={props.disabled}
        onClick={() => setOpen(true)}
      >
        {props.children ?? <DotsIcon size={16} />}
      </button>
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
