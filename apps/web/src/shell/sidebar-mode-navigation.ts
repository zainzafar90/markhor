import type { SidebarMode } from "../conversations/sidebar-rail.tsx";
import type { useDrawer } from "./use-drawer.ts";
import type { DrawerScope } from "./use-shell-width.ts";
import type { SidebarModel } from "./use-sidebar-model.ts";

/* at medium the rail opens and closes the list */
export function chooseSidebarMode(
  mode: SidebarMode,
  sidebar: Pick<SidebarModel, "mode" | "setMode">,
  drawer: Pick<ReturnType<typeof useDrawer>, "open" | "setOpen">,
  scope: DrawerScope | null,
): void {
  sidebar.setMode(mode);

  if (scope === "medium") {
    drawer.setOpen(!(drawer.open && sidebar.mode === mode));
  }
}
