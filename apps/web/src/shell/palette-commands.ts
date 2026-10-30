import type { AppSession } from "../app/app-session.ts";
import { compactChat } from "../context/compact-chat.ts";
import type { SidebarActions } from "../conversations/sidebar-actions.ts";
import type { ConversationCreator } from "../conversations/use-conversation-creator.ts";
import type { ActionState } from "../palette/palette-actions.ts";
import type { PaletteCommands } from "../palette/palette-item.ts";
import { clickFindButton } from "../find/find-button.ts";
import { openAgentPicker } from "../handoff/handoff-open.ts";
import { clickShareButton } from "../share/share-open.ts";
import { clickMoveButton } from "../transfer/transfer-open.ts";
import { openModelPicker } from "../models/model-picker.tsx";
import type { ShellDialog } from "./app-dialogs.tsx";
import { openOwnedHit, runOwnedScript, type PaletteOwners } from "./palette-owned-picks.ts";
import { settingsView, type MainView } from "./use-main-view.ts";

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
  closeDrawer(): void;
};

/* derived each render so disabled rows are never stale */
export function paletteActionState(
  inputs: PaletteInputs,
  projectOf: (conversationId: string) => string | null,
  keys: Pick<ActionState, "newChatKeys" | "projectSearchKeys">,
): ActionState {
  const chatOpen =
    inputs.view.kind === "chat" && inputs.selected !== null && inputs.chatEnvKey !== null;
  let panel: ActionState["panel"] = "unavailable";

  if (chatOpen) {
    panel = inputs.panelOpen ? "open" : "closed";
  }

  const chat =
    chatOpen && inputs.selected !== null && inputs.chatEnvKey !== null
      ? {
          envKey: inputs.chatEnvKey,
          conversationId: inputs.selected,
          projectId: projectOf(inputs.selected),
        }
      : null;

  return { hasProjects: inputs.hasProjects, panel, ...keys, chat };
}

/* scripts start through the panel's launcher */
export function paletteCommands(
  inputs: PaletteInputs,
  owners: PaletteOwners<AppSession>,
): PaletteCommands {
  const toChat = (): void => {
    if (inputs.view.kind !== "chat") {
      inputs.showView({ kind: "chat" });
    }
  };
  const shell = { ...inputs, toChat };

  return {
    run(action) {
      switch (action) {
        case "new-chat": {
          toChat();
          inputs.createChat();
          return;
        }
        case "new-project":
        case "open-folder": {
          inputs.setDialog({
            kind: "new-project",
            tab: action === "open-folder" ? "open" : "create",
          });
          return;
        }
        case "archived": {
          inputs.closeDrawer();
          inputs.showView({ kind: "archived" });
          return;
        }
        case "prs": {
          if (inputs.chatEnvKey !== null && inputs.chatProjectId !== null) {
            inputs.actions.openView({
              kind: "prs",
              envKey: inputs.chatEnvKey,
              projectId: inputs.chatProjectId,
            });
          }

          return;
        }
        case "usage":
        case "schedule": {
          inputs.actions.openView({ kind: action, envKey: inputs.currentEnv });
          return;
        }
        case "agents": {
          inputs.actions.openView(settingsView("agents", { envKey: inputs.currentEnv }));
          return;
        }
        case "connections": {
          inputs.actions.openView(settingsView("servers"));
          return;
        }
        case "settings": {
          inputs.actions.openView(settingsView(null));
          return;
        }
        case "worktrees": {
          inputs.actions.openView({ kind: "worktrees", envKey: inputs.currentEnv, projectId: null });
          return;
        }
        case "worktree-settings": {
          inputs.actions.openView(
            settingsView("worktrees", {
              envKey: inputs.chatEnvKey ?? inputs.currentEnv,
              projectId: inputs.chatProjectId,
            }),
          );
          return;
        }
        case "project-settings":
        case "new-worktree-chat": {
          if (inputs.chatEnvKey !== null && inputs.chatProjectId !== null) {
            inputs.setDialog({
              kind: action === "project-settings" ? "project-settings" : "new-worktree",
              envKey: inputs.chatEnvKey,
              projectId: inputs.chatProjectId,
            });
          }

          return;
        }
        case "toggle-panel": {
          inputs.togglePanel();
          return;
        }
        case "switch-model": {
          openModelPicker();
          return;
        }
        case "switch-agent": {
          openAgentPicker();
          return;
        }
        case "find-in-chat": {
          clickFindButton();
          return;
        }
        case "share-chat": {
          clickShareButton();
          return;
        }
        case "move-chat": {
          clickMoveButton();
          return;
        }
        case "project-search": {
          if (inputs.selected !== null && inputs.chatEnvKey !== null) {
            inputs.setDialog({
              kind: "project-search",
              envKey: inputs.chatEnvKey,
              conversationId: inputs.selected,
            });
          }

          return;
        }
        case "compact-context": {
          if (inputs.selected !== null) {
            compactChat(inputs.session, inputs.session.sync.view(inputs.selected));
          }
        }
      }
    },
    openChat(_envKey, conversationId) {
      toChat();
      inputs.open(conversationId);
    },
    openHit(envKey, hit) {
      openOwnedHit(owners, shell, envKey, hit);
    },
    newChatIn(envKey, projectId, worktree = false) {
      toChat();

      if (worktree) {
        inputs.setDialog({ kind: "new-worktree", envKey, projectId });
        return;
      }

      inputs.open(inputs.creator.create({ envKey, harness: null, projectId, mode: null }));
    },
    openSetting(setting) {
      inputs.actions.openView(settingsView(setting === "theme" ? "appearance" : "general"));
    },
    openFile(envKey, conversationId, path) {
      inputs.setDialog({ kind: "file", envKey, conversationId, path });
    },
    runScript(envKey, conversationId, name) {
      runOwnedScript(owners, shell, { envKey, conversationId, name });
    },
  };
}
