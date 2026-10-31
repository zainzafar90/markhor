import type { useDrawer } from "./use-drawer.ts";
import type { DrawerScope } from "./use-shell-width.ts";

/* Chats: leaves settings, else toggles the medium list */
export function chooseChats(
  settingsOpen: boolean,
  drawer: Pick<ReturnType<typeof useDrawer>, "open" | "setOpen">,
  scope: DrawerScope | null,
  leaveSettings: () => void,
): void {
  if (settingsOpen) {
    leaveSettings();
    return;
  }

  if (scope === "medium") {
    drawer.setOpen(!drawer.open);
  }
}
