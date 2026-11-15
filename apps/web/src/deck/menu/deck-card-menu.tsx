import { useRef, type ReactElement } from "react";

import { DotsIcon } from "../../art/icon.tsx";
import { withMenuIcons } from "../../art/menu-icons.tsx";
import { copyText } from "../../ui/browser-copy.ts";
import { sideMenuItems } from "../../shell/side-chat/side-chat-menu.ts";
import { useDrawerScope } from "../../shell/use-shell-width.ts";
import { Menu } from "../../ui/menu.tsx";
import { useChatMarks } from "../../conversations/use-chat-marks.ts";
import { keepMenuItem } from "../../sidebar/shelve/shelve-menu.ts";
import { deckCardActions } from "../card/deck-card-actions.ts";
import type { DeckMenuControl } from "./use-deck-menu.ts";

export function DeckCardMenu(props: {
  title: string;
  conversationId: string;
  envKey: string;
  branch: string | null;
  kept: boolean;
  menu: DeckMenuControl;
  onShelve(): void;
  onOpen(): void;
}): ReactElement {
  const anchor = useRef<HTMLButtonElement | null>(null);
  /* menu clears the whole card */
  const card = useRef<HTMLElement | null>(null);
  const pointer = useRef<HTMLSpanElement>(null);
  const { state, show, hide } = props.menu;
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
        ref={(element) => {
          anchor.current = element;
          card.current = element?.closest<HTMLElement>(".deck-card") ?? element;
        }}
        type="button"
        className="deck-card-shelve"
        aria-label={`Actions for ${props.title}`}
        aria-haspopup="menu"
        aria-expanded={state !== null}
        onClick={() => {
          props.onOpen();
          show(null);
        }}
      >
        <DotsIcon size={16} />
      </button>
      {state?.point && (
        <span
          ref={pointer}
          className="deck-menu-point"
          style={{ left: state.point.x, top: state.point.y }}
        />
      )}
      {state !== null && (
        <Menu
          label={`Actions for ${props.title}`}
          items={withMenuIcons(items)}
          anchor={state.point ? pointer : card}
          align={state.point ? "start" : "end"}
          onClose={(refocus) => {
            hide();

            if (refocus) {
              anchor.current?.focus();
            }
          }}
        />
      )}
    </>
  );
}
