import type { AppSession } from "../app/app-session.ts";
import { compactChat } from "../context/compact-chat.ts";
import type { SidebarActions } from "../conversations/sidebar-actions.ts";
import type { ConversationCreator } from "../conversations/use-conversation-creator.ts";
import type { ActionState } from "../palette/palette-actions.ts";
import type { PaletteCommands } from "../palette/palette-item.ts";
import { clickFindButton } from "../find/find-bar.tsx";
import { openModelPicker } from "../models/model-picker.tsx";
import type { ShellDialog } from "./app-dialogs.tsx";
import type { MainView } from "./use-main-view.ts";

export type PaletteInputs = {
  session: AppSession;
  view: MainView;
  selected: string | null;
  chatEnvKey: string | null;
  panelOpen: boolean;
  hasProjects: boolean;
  newChatKeys: string;
  currentEnv: string;
  creator: ConversationCreator;
  actions: SidebarActions;
  open(id: string): void;
  createChat(): void;
  showView(view: MainView): void;
  setDialog(dialog: ShellDialog): void;
  showSettings(): void;
  togglePanel(): void;
  closeDrawer(): void;
};

/* derived each render so disabled rows are never stale */
export function paletteActionState(
  inputs: PaletteInputs,
  projectOf: (conversationId: string) => string | null,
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

  return { hasProjects: inputs.hasProjects, panel, newChatKeys: inputs.newChatKeys, chat };
}

/* scripts start through the panel's launcher */
export function paletteCommands(
  inputs: PaletteInputs,
  startScript: (conversationId: string, name: string) => void,
): PaletteCommands {
  const toChat = (): void => {
    if (inputs.view.kind !== "chat") {
      inputs.showView({ kind: "chat" });
    }
  };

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
        case "usage": {
          inputs.actions.openUsage(inputs.currentEnv);
          return;
        }
        case "settings": {
          inputs.showSettings();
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
        case "find-in-chat": {
          clickFindButton();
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
      if (envKey !== inputs.session.environment.key) {
        return;
      }

      toChat();
      inputs.open(hit.conversation_id);
      void inputs.session.sync.view(hit.conversation_id).jumpTo({
        blockId: hit.block_id,
        ordinal: hit.ordinal,
      });
    },
    newChatIn(envKey, projectId) {
      toChat();
      inputs.open(inputs.creator.create({ envKey, harness: null, projectId, mode: null }));
    },
    openSetting(setting) {
      if (setting === "worktrees") {
        inputs.actions.openWorktrees(inputs.currentEnv, null);
        return;
      }

      inputs.showSettings();
    },
    openFile(envKey, conversationId, path) {
      inputs.setDialog({ kind: "file", envKey, conversationId, path });
    },
    runScript(envKey, conversationId, name) {
      if (envKey !== inputs.session.environment.key) {
        return;
      }

      if (!inputs.panelOpen) {
        inputs.togglePanel();
      }

      startScript(conversationId, name);
    },
  };
}
