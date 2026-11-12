import type { ConversationCreator } from "../conversations/use-conversation-creator.ts";
import type { ChatRow } from "../conversations/sidebar-chat-rows.ts";
import type { ChatWorkspace } from "./chat-workspace.ts";
import type { MainView } from "./use-main-view.ts";
import type { PanelControls } from "./use-panel-state.ts";
import type { WorkspaceIndex } from "./use-workspace-index.ts";

export type MainContentProps = {
  view: MainView;
  selected: string | null;
  workspace: ChatWorkspace | null;
  index: WorkspaceIndex;
  creator: ConversationCreator;
  /* a failed lookup is no answer */
  allChatsAnswered: boolean;
  panel: PanelControls;
  inert: boolean;
  /* the deck's chats, for the away summary */
  awayRows: readonly ChatRow[];
  onCreate(): void;
  onAddProject(): void;
  onOpen(id: string): void;
  onOpenView(view: MainView): void;
  onOpenDrawer: (() => void) | null;
  onSearchProject: (() => void) | null;
  onOpenProject(envKey: string, projectId: string): void;
};
