import { useCallback } from "react";

import { useActionHotkey } from "../shortcuts/use-action-hotkey.ts";
import { goBack, goForward } from "./history-position.ts";
import { inMacApp } from "./shell-bridge.ts";
import { useShellCommands } from "./shell-commands.ts";
import { toggleSidebarCollapsed, useSidebarHidden } from "./sidebar-collapse.ts";
import type { useDrawer } from "./use-drawer.ts";
import type { DrawerScope } from "./use-shell-width.ts";

/* menu bar items and the Mac keys; browsers keep their own; true when the sidebar is out */
export function useChromeCommands(
  drawer: ReturnType<typeof useDrawer>,
  drawerScope: DrawerScope | null,
  createChat: () => void,
): boolean {
  const { open: drawerOpen, setOpen: setDrawerOpen } = drawer;
  const mac = inMacApp();
  const toggleSidebar = useCallback(() => {
    return drawerScope === null ? toggleSidebarCollapsed() : setDrawerOpen(!drawerOpen);
  }, [drawerScope, drawerOpen, setDrawerOpen]);

  useShellCommands({
    back: goBack,
    forward: goForward,
    "toggle-sidebar": toggleSidebar,
    "new-chat": createChat,
  });
  useActionHotkey("nav.back", mac ? goBack : null);
  useActionHotkey("nav.forward", mac ? goForward : null);
  useActionHotkey("sidebar.toggle", mac ? toggleSidebar : null);

  return useSidebarHidden();
}
