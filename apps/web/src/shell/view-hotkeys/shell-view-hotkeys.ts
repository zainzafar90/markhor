import { askToLeave } from "../../file-editor/file-editor-leave.ts";
import { useActionHotkey } from "../../shortcuts/use-action-hotkey.ts";
import type { ChatWorkspace } from "../chat-workspace.ts";
import type { MainView } from "../use-main-view.ts";

export type ViewAction = "view.archived" | "view.schedule" | "view.prs";

/* null: no open chat to scope the view */
export function viewForAction(
  action: ViewAction,
  workspace: Pick<ChatWorkspace, "envKey" | "summary"> | null,
): MainView | null {
  if (action === "view.archived") {
    return { kind: "archived" };
  }

  if (workspace === null) {
    return null;
  }

  if (action === "view.schedule") {
    return { kind: "schedule", envKey: workspace.envKey };
  }

  const projectId = workspace.summary?.project_id ?? null;

  return projectId === null ? null : { kind: "prs", envKey: workspace.envKey, projectId };
}

export async function openViewGuarded(
  view: MainView,
  showView: (view: MainView) => void,
  closeDrawer: () => void,
  ask: () => Promise<boolean> = askToLeave,
): Promise<void> {
  if (await ask()) {
    closeDrawer();
    showView(view);
  }
}

function useViewHotkey(
  action: ViewAction,
  showView: (view: MainView) => void,
  closeDrawer: () => void,
  workspace: ChatWorkspace | null,
): void {
  const view = viewForAction(action, workspace);

  useActionHotkey(
    action,
    view === null ? null : () => void openViewGuarded(view, showView, closeDrawer),
  );
}

export function useViewHotkeys(
  showView: (view: MainView) => void,
  closeDrawer: () => void,
  workspace: ChatWorkspace | null,
): void {
  useViewHotkey("view.archived", showView, closeDrawer, workspace);
  useViewHotkey("view.schedule", showView, closeDrawer, workspace);
  useViewHotkey("view.prs", showView, closeDrawer, workspace);
}
