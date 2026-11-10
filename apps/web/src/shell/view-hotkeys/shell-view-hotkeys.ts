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

function useViewHotkey(
  action: ViewAction,
  showView: (view: MainView) => void,
  closeDrawer: () => void,
  workspace: ChatWorkspace | null,
): void {
  const view = viewForAction(action, workspace);

  useActionHotkey(
    action,
    view === null
      ? null
      : () => {
          closeDrawer();
          showView(view);
        },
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
