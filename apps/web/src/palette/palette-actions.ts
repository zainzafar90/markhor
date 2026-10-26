import { PROJECT_SEARCH_KEYS } from "../project-search/use-project-search-hotkey.ts";
import { paletteItem, type PaletteItem } from "./palette-item.ts";

/* read at each render, never cached */
export type ActionState = {
  hasProjects: boolean;
  panel: "open" | "closed" | "unavailable";
  newChatKeys: string;
  /* the open chat, for files and scripts */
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
        hint: state.chat === null ? "Open a chat first" : PROJECT_SEARCH_KEYS,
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
    paletteItem(
      "action:switch-model",
      "Switch model…",
      [],
      { kind: "action", action: "switch-model" },
      {
        disabled: !chatOpen,
        keywords: "model change agent opus sonnet gpt",
        hint: chatOpen ? "" : "Open a chat first",
      },
    ),
    paletteItem(
      "action:find-in-chat",
      "Find in chat",
      [],
      { kind: "action", action: "find-in-chat" },
      {
        disabled: !chatOpen,
        keywords: "search find text match in this chat",
        hint: chatOpen ? "" : "Open a chat first",
      },
    ),
    paletteItem(
      "action:share-chat",
      "Share…",
      [],
      { kind: "action", action: "share-chat" },
      {
        disabled: !chatOpen,
        keywords: "share export markdown html file send copy download",
        hint: chatOpen ? "" : "Open a chat first",
      },
    ),
    paletteItem(
      "action:compact-context",
      "Compact context",
      [],
      { kind: "action", action: "compact-context" },
      {
        disabled: !chatOpen,
        keywords: "compact summarize context window tokens",
        hint: chatOpen ? "" : "Open a chat first",
      },
    ),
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

export const SETTING_ITEMS: readonly PaletteItem[] = [
  paletteItem(
    "setting:theme",
    "Theme",
    ["Settings"],
    { kind: "setting", setting: "theme" },
    {
      keywords: "appearance import vs code",
    },
  ),
  paletteItem("setting:agent", "Default agent", ["Settings"], {
    kind: "setting",
    setting: "agent",
  }),
  paletteItem("setting:environments", "Environments", ["Settings"], {
    kind: "setting",
    setting: "environments",
  }),
  paletteItem("setting:worktrees", "Worktrees", ["Settings"], {
    kind: "setting",
    setting: "worktrees",
  }),
];
