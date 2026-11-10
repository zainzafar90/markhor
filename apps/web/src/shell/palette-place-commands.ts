import type { ActionId } from "../palette/palette-item.ts";
import type { PaletteInputs } from "./palette-inputs.ts";
import { settingsView } from "./use-main-view.ts";
import { settingsEntryView } from "./use-settings-entry.ts";

type PlaceAction = Extract<
  ActionId,
  | "agents"
  | "connections"
  | "settings"
  | "worktrees"
  | "worktree-settings"
  | "project-settings"
  | "new-worktree-chat"
>;

/* old routes map to settings or project dialog */
export function runPlaceAction(action: PlaceAction, inputs: PaletteInputs): void {
  const { chatEnvKey, chatProjectId } = inputs;

  switch (action) {
    case "agents": {
      inputs.actions.openView(settingsView("agents", { envKey: inputs.currentEnv }));
      return;
    }
    case "connections": {
      inputs.actions.openView(settingsView("servers"));
      return;
    }
    case "settings": {
      inputs.actions.openView(settingsEntryView(chatEnvKey, chatProjectId));
      return;
    }
    case "worktrees": {
      inputs.actions.openView({ kind: "worktrees", envKey: inputs.currentEnv, projectId: null });
      return;
    }
    case "worktree-settings": {
      inputs.actions.openView(
        settingsView("worktrees", {
          envKey: chatEnvKey ?? inputs.currentEnv,
          projectId: chatProjectId,
        }),
      );
      return;
    }
    case "project-settings":
    case "new-worktree-chat": {
      if (chatEnvKey !== null && chatProjectId !== null) {
        inputs.setDialog({
          kind: action === "project-settings" ? "project-settings" : "new-worktree",
          envKey: chatEnvKey,
          projectId: chatProjectId,
        });
      }
    }
  }
}
