import { useLayoutEffect, useRef, type ReactElement, type RefObject } from "react";

import { ConversationSidebar, type SidebarProps } from "../conversations/conversation-sidebar.tsx";
import { SidebarActionsContext, type SidebarActions } from "../conversations/sidebar-actions.ts";
import { Deck } from "../deck/deck.tsx";
import type { DeckState } from "../deck/use-deck-state.ts";
import type { useDrawer } from "./use-drawer.ts";
import type { DrawerScope } from "./use-shell-width.ts";

function firstVisibleButton(list: Element): HTMLElement | undefined {
  return [...list.querySelectorAll<HTMLElement>("button")].find((button) => button.offsetWidth > 0);
}

/* focus goes in on open and back to the opener on close */
function useDrawerFocus(wrap: RefObject<HTMLDivElement | null>, open: boolean): void {
  const opener = useRef<HTMLElement | null>(null);

  useLayoutEffect(() => {
    const list = wrap.current?.querySelector(".sidebar");
    const focused = document.activeElement;

    if (open) {
      opener.current = focused instanceof HTMLElement ? focused : null;

      if (list && !list.contains(focused)) {
        firstVisibleButton(list)?.focus();
      }

      return;
    }

    if (opener.current?.isConnected && list?.contains(focused)) {
      opener.current.focus();
    }

    opener.current = null;
  }, [wrap, open]);
}

/* medium keeps the rail live; CSS hides the closed list */
export function ShellSidebar(props: {
  scope: DrawerScope | null;
  drawer: ReturnType<typeof useDrawer>;
  actions: SidebarActions;
  sidebar: SidebarProps;
  /* set where the list is a column: the deck replaces it */
  deck: DeckState | null;
}): ReactElement {
  const { drawer, scope } = props;
  const wrap = useRef<HTMLDivElement>(null);

  useDrawerFocus(wrap, drawer.open);

  return (
    <>
      <div ref={wrap} className="sidebar-wrap" inert={scope === "phone" && !drawer.open}>
        <SidebarActionsContext.Provider value={props.actions}>
          {props.deck === null ? (
            <ConversationSidebar {...props.sidebar} />
          ) : (
            <Deck state={props.deck} sidebar={props.sidebar} />
          )}
        </SidebarActionsContext.Provider>
      </div>
      {drawer.open && (
        <button
          type="button"
          className="drawer-backdrop"
          aria-label="Close conversations"
          onClick={drawer.close}
        />
      )}
    </>
  );
}
