import { useProjectSearchOpener } from "../project-search/use-project-search-opener.ts";
import { useWarmProjectIndex } from "../project-search/use-warm-project-index.ts";
import type { ShellDialog } from "./app-dialogs.tsx";
import { chatWorkspace, type ChatWorkspace } from "./chat-workspace.ts";
import type { MainView } from "./use-main-view.ts";
import type { CreationState } from "../conversations/use-conversation-creator.ts";
import type { WorkspaceIndex } from "./use-workspace-index.ts";

/* the open chat's workspace, plus the project search and index warm-up that follow it */
export function useShellChatWorkspace(inputs: {
  view: MainView;
  selected: string | null;
  index: WorkspaceIndex;
  creations: ReadonlyMap<string, CreationState>;
  fallbackEnv: string;
  setDialog(dialog: ShellDialog): void;
}): { workspace: ChatWorkspace | null; searchProject: (() => void) | null } {
  const { view, selected, index } = inputs;
  const workspace =
    selected === null ? null : chatWorkspace(index, inputs.creations, selected, inputs.fallbackEnv);
  const inChat = view.kind === "chat" ? selected : null;
  const searchProject = useProjectSearchOpener(inChat, workspace?.envKey ?? null, inputs.setDialog);

  useWarmProjectIndex(inChat && workspace?.project ? selected : null, workspace?.envKey ?? null);

  return { workspace, searchProject };
}
