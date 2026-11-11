import { windowCaptureSupported } from "../attachments/window-capture.ts";
import type { AppSession } from "../app/app-session.ts";
import { compactChat } from "../context/compact-chat.ts";
import type { ActionState } from "../palette/palette-actions.ts";
import type { PaletteCommands } from "../palette/palette-item.ts";
import { openAgentPicker } from "../handoff/handoff-open.ts";
import { openModelPicker } from "../models/model-picker.tsx";
import { openOwnedHit, runOwnedScript, type PaletteOwners } from "./palette-owned-picks.ts";
import type { PaletteInputs } from "./palette-inputs.ts";
import { requestWindowCapture } from "../attachments/capture/window-capture-request.ts";
import { runChatClick } from "./palette-click/palette-chat-clicks.ts";
import { runPlaceAction } from "./palette-place-commands.ts";
import { aimAtRow } from "../settings/registry/settings-row-aim.ts";
import type { PanelTab } from "./panel-memory.ts";
import { sideChat } from "./side-chat/side-chat-store.ts";
import { settingsView } from "./use-main-view.ts";

/* derived each render; disabled rows never stale */
export function paletteActionState(
  inputs: PaletteInputs,
  projectOf: (conversationId: string) => string | null,
  keys: Pick<ActionState, "newChatKeys" | "projectSearchKeys" | "panelKeys">,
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

  return {
    hasProjects: inputs.hasProjects,
    panel,
    canReopen: inputs.canReopen,
    sideOpen: sideChat.get() !== null,
    canCapture: windowCaptureSupported(),
    ...keys,
    chat,
  };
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
        case "agents":
        case "connections":
        case "settings":
        case "worktrees":
        case "worktree-settings":
        case "project-settings":
        case "new-worktree-chat": {
          runPlaceAction(action, inputs);
          return;
        }
        case "toggle-panel": {
          inputs.togglePanel();
          return;
        }
        case "tab-terminal":
        case "tab-diff":
        case "tab-preview":
        case "tab-files": {
          inputs.toggleTab(action.slice("tab-".length) as PanelTab);
          return;
        }
        case "close-side-chat": {
          sideChat.close();
          return;
        }
        case "reopen-closed": {
          inputs.reopenClosed();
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
        case "find-in-chat":
        case "share-chat":
        case "move-chat": {
          runChatClick(action);
          return;
        }
        case "capture-window": {
          if (inputs.selected !== null && inputs.chatEnvKey !== null) {
            requestWindowCapture({ envKey: inputs.chatEnvKey, conversationId: inputs.selected });
          }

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
    openChatBeside(conversationId) {
      toChat();
      sideChat.open(inputs.selected, conversationId);
    },
    openHit(envKey, hit, query) {
      openOwnedHit(owners, shell, envKey, hit, query);
    },
    newChatIn(envKey, projectId, worktree = false) {
      toChat();

      if (worktree) {
        inputs.setDialog({ kind: "new-worktree", envKey, projectId });
        return;
      }

      inputs.open(inputs.creator.createOrReuse({ envKey, harness: null, projectId, mode: null }));
    },
    openSetting(section, anchor) {
      aimAtRow(anchor);
      inputs.actions.openView(settingsView(section));
    },
    openFile(envKey, conversationId, path) {
      inputs.setDialog({ kind: "file", envKey, conversationId, path });
    },
    runScript(envKey, conversationId, name) {
      runOwnedScript(owners, shell, { envKey, conversationId, name });
    },
  };
}
