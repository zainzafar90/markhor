import { useLayoutEffect, useRef, type ReactElement, type RefObject } from "react";

import { ConversationSidebar, type SidebarProps } from "../conversations/conversation-sidebar.tsx";
import { SidebarActionsContext, type SidebarActions } from "../conversations/sidebar-actions.ts";
import { FanOutGroupFailures } from "../fan-out/fan-out-group-failures.tsx";
import { Deck } from "../deck/deck.tsx";
import type { DeckState } from "../deck/use-deck-state.ts";
import { ChromeNav } from "./chrome-nav.tsx";
import { inMacApp } from "./shell-bridge.ts";
import { useSidebarHidden } from "./sidebar-collapse.ts";
import { ShellResizeHandle } from "./shell-resize-handle.tsx";
import { sidebarFocusTarget } from "./shell-focus.ts";
import type { useDrawer } from "./use-drawer.ts";
import type { DrawerScope } from "./use-shell-width.ts";

function firstVisibleButton(list: Element): HTMLElement | undefined {
  return [...list.querySelectorAll<HTMLElement>("button")].find((button) => button.offsetWidth > 0);
}

/* focus goes in on open and back to the opener on close */
function useDrawerFocus(
  wrap: RefObject<HTMLDivElement | null>,
  open: boolean,
  scope: DrawerScope | null,
): void {
  const opener = useRef<HTMLElement | null>(null);
  const lastFocused = useRef<Element | null>(document.activeElement);
  const lastList = useRef<Element | null>(null);

  useLayoutEffect(() => {
    const onFocus = (): void => {
      lastFocused.current = document.activeElement;
    };

    document.addEventListener("focusin", onFocus);

    return () => document.removeEventListener("focusin", onFocus);
  }, []);

  useLayoutEffect(() => {
    const list = wrap.current?.querySelector(".sidebar, .deck");
    const previousList = lastList.current;

    lastList.current = list ?? null;
    const focused =
      document.activeElement === document.body ? lastFocused.current : document.activeElement;

    if (open) {
      opener.current = focused instanceof HTMLElement ? focused : null;

      if (list && !list.contains(focused)) {
        firstVisibleButton(list)?.focus();
      }

      return;
    }

    const target = sidebarFocusTarget(
      Boolean(
        list?.contains(focused) ||
        previousList?.contains(focused) ||
        (focused instanceof Element && focused.closest(".fan-out-group-failures")),
      ),
      scope === null,
      Boolean(opener.current?.isConnected && opener.current.offsetWidth > 0),
    );

    if (target === "opener") {
      opener.current?.focus();
    }

    if (target === "toggle") {
      const toggle = document.querySelector<HTMLElement>(
        '.pane-header [aria-label="Open conversations"], .sidebar-rail button',
      );

      toggle?.focus();
    }

    opener.current = null;
  }, [wrap, open, scope]);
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
  const hidden = useSidebarHidden();

  useDrawerFocus(wrap, drawer.open, scope);

  return (
    <>
      <div ref={wrap} className="sidebar-wrap" inert={scope === "phone" && !drawer.open}>
        {inMacApp() && !hidden && (
          <div className="chrome-row" data-tauri-drag-region="deep">
            <ChromeNav />
          </div>
        )}
        <SidebarActionsContext.Provider value={props.actions}>
          <FanOutGroupFailures />
          {props.deck === null ? (
            <ConversationSidebar {...props.sidebar} />
          ) : (
            <Deck state={props.deck} sidebar={props.sidebar} />
          )}
        </SidebarActionsContext.Provider>
        <ShellResizeHandle kind="sidebar" />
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
