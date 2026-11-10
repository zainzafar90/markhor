import type { AppSession } from "../app/app-session.ts";
import type { SidebarActions } from "../conversations/sidebar-actions.ts";
import type { ConversationCreator } from "../conversations/use-conversation-creator.ts";
import type { ShellDialog } from "./app-dialogs.tsx";
import type { PanelTab } from "./panel-memory.ts";
import type { MainView } from "./use-main-view.ts";

export type PaletteInputs = {
  session: AppSession;
  view: MainView;
  selected: string | null;
  chatEnvKey: string | null;
  chatProjectId: string | null;
  panelOpen: boolean;
  hasProjects: boolean;
  currentEnv: string;
  creator: ConversationCreator;
  actions: SidebarActions;
  open(id: string): void;
  createChat(): void;
  showView(view: MainView): void;
  setDialog(dialog: ShellDialog): void;
  togglePanel(): void;
  toggleTab(tab: PanelTab): void;
  canReopen: boolean;
  reopenClosed(): void;
  closeDrawer(): void;
};
