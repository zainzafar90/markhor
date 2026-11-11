import { useRef, useState, type ReactElement, type ReactNode } from "react";

import { DotsIcon } from "../../art/icon.tsx";
import { Menu, type MenuItem } from "../../ui/menu.tsx";

function triggerClass(props: { children?: ReactNode; matchIcons?: boolean }): string {
  if (!props.children) {
    return "icon-button small";
  }

  return props.matchIcons ? "tool-button tool-button-label" : "button small";
}

export function SettingsMenu(props: {
  label: string;
  items: readonly MenuItem[];
  children?: ReactNode;
  disabled?: boolean;
  /* labelled, but styled like the icon buttons beside it */
  matchIcons?: boolean;
}): ReactElement {
  const anchor = useRef<HTMLButtonElement>(null);
  const [open, setOpen] = useState(false);

  return (
    <>
      <button
        ref={anchor}
        type="button"
        className={triggerClass(props)}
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
