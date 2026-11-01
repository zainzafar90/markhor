import { useRef, useState, type ReactElement } from "react";

import { DotsIcon } from "../art/icon.tsx";
import { Menu } from "../ui/menu.tsx";
import { Tooltip } from "../ui/tooltip.tsx";
import { previewMoreItems, type PreviewMoreProps } from "./preview-more-items.ts";

export function PreviewMoreMenu(props: PreviewMoreProps): ReactElement {
  const trigger = useRef<HTMLButtonElement>(null);
  const [open, setOpen] = useState(false);

  return (
    <>
      <Tooltip label="More" prefer="below">
        <button
          ref={trigger}
          type="button"
          className="icon-button"
          aria-label="Preview menu"
          aria-haspopup="menu"
          aria-expanded={open}
          onClick={() => setOpen(true)}
        >
          <DotsIcon size={14} />
        </button>
      </Tooltip>
      {open && (
        <Menu
          label="Preview menu"
          items={previewMoreItems(props)}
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
