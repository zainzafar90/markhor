import { captureActionItem } from "./capture/palette-capture-action.ts";
import { chatActionItems } from "./palette-chat-actions.ts";
import { SETTINGS_ROWS } from "../settings/registry/settings-registry.ts";
import { paletteItem, type PaletteItem } from "./palette-item.ts";
import {
  panelTabItems,
  type PanelAvailability,
  type PanelKeys,
} from "./panel/palette-panel-actions.ts";
import { settingRowItems } from "./settings-rows/palette-settings-rows.ts";

/* read at each render, never cached */
export type ActionState = {
  hasProjects: boolean;
  panel: PanelAvailability;
  canReopen?: boolean;
  sideOpen?: boolean;
  canCapture?: boolean;
  newChatKeys: string;
  projectSearchKeys: string;
  panelKeys?: PanelKeys;
  chat: { envKey: string; conversationId: string; projectId: string | null } | null;
};

export function actionItems(state: ActionState): PaletteItem[] {
  const panelLabel = state.panel === "open" ? "Hide session panel" : "Show session panel";
  const chatOpen = state.panel !== "unavailable";

  return [
    paletteItem(
      "action:go-to-file",
      "Go to file…",
      [],
      { kind: "submenu", menu: "files" },
      {
        disabled: state.chat === null,
        keywords: "open file find path",
        hint: state.chat === null ? "Open a chat first" : "",
      },
    ),
    paletteItem(
      "action:project-search",
      "Search the project…",
      [],
      { kind: "action", action: "project-search" },
      {
        disabled: state.chat === null,
        keywords: "search find grep text code content files folder",
        hint: state.chat === null ? "Open a chat first" : state.projectSearchKeys,
      },
    ),
    paletteItem(
      "action:bookmarks",
      "Bookmarks in this chat…",
      [],
      { kind: "submenu", menu: "bookmarks" },
      {
        disabled: state.chat === null,
        keywords: "bookmark saved marked messages jump",
        hint: state.chat === null ? "Open a chat first" : "",
      },
    ),
    paletteItem(
      "action:new-chat",
      "New chat",
      [],
      { kind: "action", action: "new-chat" },
      { hint: state.newChatKeys },
    ),
    paletteItem(
      "action:new-chat-in",
      "New chat in project…",
      [],
      { kind: "submenu", menu: "new-chat-in" },
      { disabled: !state.hasProjects, hint: state.hasProjects ? "" : "No projects yet" },
    ),
    paletteItem("action:new-project", "New project", [], {
      kind: "action",
      action: "new-project",
    }),
    paletteItem("action:open-folder", "Open folder", ["As a project"], {
      kind: "action",
      action: "open-folder",
    }),
    paletteItem(
      "action:prs",
      "Pull requests",
      [],
      { kind: "action", action: "prs" },
      {
        disabled: state.chat?.projectId == null,
        keywords: "pull request pr github checks review",
        hint: state.chat?.projectId == null ? "Open a chat in a project first" : "",
      },
    ),
    paletteItem("action:archived", "Archived chats", [], { kind: "action", action: "archived" }),
    paletteItem(
      "action:usage",
      "Usage and limits",
      [],
      { kind: "action", action: "usage" },
      { keywords: "tokens cost rate limits quota subscription" },
    ),
    paletteItem(
      "action:schedule",
      "Scheduled tasks",
      [],
      { kind: "action", action: "schedule" },
      { keywords: "schedule timer cron recurring repeat later automation" },
    ),
    paletteItem(
      "action:agents",
      "Agent CLIs",
      [],
      { kind: "action", action: "agents" },
      { keywords: "agents claude codex opencode pi install update version sign in login cli" },
    ),
    paletteItem(
      "action:connections",
      "Servers and devices",
      [],
      { kind: "action", action: "connections" },
      {
        keywords:
          "connections servers pair add remove rename switch off devices environments machines",
      },
    ),
    paletteItem(
      "action:worktrees",
      "Worktrees",
      [],
      { kind: "action", action: "worktrees" },
      { keywords: "worktree branches folders list cleanup remove pr" },
    ),
    paletteItem(
      "action:worktree-settings",
      "Worktree settings",
      [],
      { kind: "action", action: "worktree-settings" },
      { keywords: "worktree branch prefix folder cleanup idle days setup script files copied" },
    ),
    paletteItem(
      "action:project-settings",
      "Project settings…",
      [],
      { kind: "action", action: "project-settings" },
      {
        disabled: state.chat?.projectId == null,
        keywords: "project name agent reference folders setup script",
        hint: state.chat?.projectId == null ? "Open a chat in a project first" : "",
      },
    ),
    paletteItem(
      "action:new-worktree-chat",
      "New worktree chat",
      [],
      { kind: "action", action: "new-worktree-chat" },
      {
        disabled: state.chat?.projectId == null,
        keywords: "branch isolated worktree new chat",
        hint: state.chat?.projectId == null ? "Open a chat in a project first" : "",
      },
    ),
    paletteItem(
      "action:settings",
      "Settings",
      [],
      { kind: "action", action: "settings" },
      {
        keywords: "preferences",
      },
    ),
    paletteItem(
      "action:theme",
      "Change theme…",
      [],
      { kind: "submenu", menu: "theme" },
      {
        keywords: "appearance colour color dark light",
      },
    ),
    ...chatActionItems(chatOpen, state.canReopen === true, state.sideOpen === true),
    ...(state.canCapture === true ? [captureActionItem(chatOpen)] : []),
    ...panelTabItems(state.panel, state.panelKeys),
    paletteItem(
      "action:toggle-panel",
      state.panel === "unavailable" ? "Toggle session panel" : panelLabel,
      [],
      { kind: "action", action: "toggle-panel" },
      {
        disabled: state.panel === "unavailable",
        keywords: "toggle session panel sidebar",
        hint: state.panel === "unavailable" ? "Open a chat first" : "",
      },
    ),
  ];
}

export const SETTING_ITEMS: readonly PaletteItem[] = settingRowItems(SETTINGS_ROWS);
