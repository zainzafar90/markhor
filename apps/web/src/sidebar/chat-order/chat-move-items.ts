import type { SidebarActions } from "../../conversations/sidebar-actions.ts";
import type { MenuItem } from "../../ui/menu.tsx";

export function chatMoveItems(id: string, actions: SidebarActions): MenuItem[] {
  const near = actions.chatMoves.get(id);

  if (near === undefined) {
    return [];
  }

  return [
    {
      id: "move-up",
      label: "Move up",
      hint: "Alt+Up",
      disabled: near.up === null,
      run: () => near.up !== null && actions.moveChat(id, near.up, "before"),
    },
    {
      id: "move-down",
      label: "Move down",
      hint: "Alt+Down",
      disabled: near.down === null,
      run: () => near.down !== null && actions.moveChat(id, near.down, "after"),
    },
  ];
}
