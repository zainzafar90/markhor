import { useRef, useState, type ReactElement } from "react";

import { DotsIcon } from "../../art/icon.tsx";
import { copyText } from "../../ui/browser-copy.ts";
import { Menu } from "../../ui/menu.tsx";
import { deckCardActions } from "./deck-card-actions.ts";

export function DeckCardMenu(props: {
  title: string;
  branch: string | null;
  onShelve(): void;
  onOpen(): void;
}): ReactElement {
  const anchor = useRef<HTMLButtonElement>(null);
  const [open, setOpen] = useState(false);
  const items = deckCardActions(props.branch, (branch) => void copyText(branch), props.onShelve);

  return (
    <>
      <button
        ref={anchor}
        type="button"
        className="deck-card-shelve"
        aria-label={`Actions for ${props.title}`}
        aria-haspopup="menu"
        aria-expanded={open}
        onClick={() => {
          props.onOpen();
          setOpen(true);
        }}
      >
        <DotsIcon size={16} />
      </button>
      {open && (
        <Menu
          label={`Actions for ${props.title}`}
          items={items}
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
