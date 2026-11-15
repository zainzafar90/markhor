import { useRef, useState, type ReactElement } from "react";

import { DotsIcon } from "../../art/icon.tsx";
import { withMenuIcons } from "../../art/menu-icons.tsx";
import { copyText } from "../../ui/browser-copy.ts";
import { sideMenuItems } from "../../shell/side-chat/side-chat-menu.ts";
import { useDrawerScope } from "../../shell/use-shell-width.ts";
import { Menu } from "../../ui/menu.tsx";
import { useChatMarks } from "../../conversations/use-chat-marks.ts";
import { keepMenuItem } from "../../sidebar/shelve/shelve-menu.ts";
import { deckCardActions } from "./deck-card-actions.ts";

export function DeckCardMenu(props: {
  title: string;
  conversationId: string;
  envKey: string;
  branch: string | null;
  kept: boolean;
  onShelve(): void;
  onOpen(): void;
}): ReactElement {
  const anchor = useRef<HTMLButtonElement>(null);
  /* menu clears the whole card */
  const card = useRef<HTMLElement | null>(null);
  const [open, setOpen] = useState(false);
  const desktop = useDrawerScope() === null;
  const mark = useChatMarks();
  const items = [
    ...sideMenuItems(props.conversationId, null, desktop),
    keepMenuItem(props.kept, (change) => void mark(props.envKey, props.conversationId, change)),
    ...deckCardActions(props.branch, (branch) => void copyText(branch), props.onShelve),
  ];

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
          card.current = anchor.current?.closest<HTMLElement>(".deck-card") ?? anchor.current;
          props.onOpen();
          setOpen(true);
        }}
      >
        <DotsIcon size={16} />
      </button>
      {open && (
        <Menu
          label={`Actions for ${props.title}`}
          items={withMenuIcons(items)}
          anchor={card}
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
