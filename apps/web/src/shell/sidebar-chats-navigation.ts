import type { useDrawer } from "./use-drawer.ts";
import type { DrawerScope } from "./use-shell-width.ts";

/* the rail's Chats button: leaves settings, else opens or closes the medium list */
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
