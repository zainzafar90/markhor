import type { ReactElement } from "react";

import { ConversationSidebar, type SidebarProps } from "../conversations/conversation-sidebar.tsx";
import { SidebarActionsContext, type SidebarActions } from "../conversations/sidebar-actions.ts";
import type { useDrawer } from "./use-drawer.ts";
import type { DrawerScope } from "./use-shell-width.ts";

/* medium keeps the rail live; CSS hides the closed list */
export function ShellSidebar(props: {
  scope: DrawerScope | null;
  drawer: ReturnType<typeof useDrawer>;
  actions: SidebarActions;
  sidebar: SidebarProps;
}): ReactElement {
  const { drawer, scope } = props;

  return (
    <>
      <div className="sidebar-wrap" inert={scope === "phone" && !drawer.open}>
        <SidebarActionsContext.Provider value={props.actions}>
          <ConversationSidebar {...props.sidebar} />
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
