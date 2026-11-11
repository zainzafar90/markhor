import type { SearchHit } from "../contract/conversation/search-contract.ts";
import type { SettingsSectionId } from "../settings/page/settings-sections.ts";
import type { ThemeChoice } from "../theme/theme-choice.ts";
import type { Theme } from "../theme/theme-roles.ts";

export type PaletteMenu = "root" | "new-chat-in" | "theme" | "files" | "bookmarks";

export type ActionId =
  | "new-chat"
  | "new-project"
  | "open-folder"
  | "archived"
  | "usage"
  | "schedule"
  | "agents"
  | "connections"
  | "prs"
  | "settings"
  | "worktrees"
  | "worktree-settings"
  | "project-settings"
  | "new-worktree-chat"
  | "toggle-panel"
  | "reopen-closed"
  | "tab-terminal"
  | "tab-diff"
  | "tab-preview"
  | "tab-files"
  | "switch-model"
  | "switch-agent"
  | "compact-context"
  | "find-in-chat"
  | "share-chat"
  | "move-chat"
  | "capture-window"
  | "project-search"
  | "close-side-chat";

export type PaletteTarget =
  | { kind: "action"; action: ActionId }
  | { kind: "submenu"; menu: Exclude<PaletteMenu, "root"> }
  | { kind: "chat"; envKey: string; conversationId: string }
  | { kind: "project"; envKey: string; projectId: string; worktree?: boolean }
  | { kind: "setting"; section: SettingsSectionId; anchor: string }
  | { kind: "theme"; choice: ThemeChoice; swatch?: Theme }
  | { kind: "hit"; envKey: string; hit: SearchHit }
  | { kind: "file"; envKey: string; conversationId: string; path: string }
  | { kind: "script"; envKey: string; conversationId: string; name: string };

/* what the shell does on pick */
export type PaletteCommands = {
  run(action: ActionId): void;
  openChat(envKey: string, conversationId: string): void;
  openChatBeside(conversationId: string): void;
  openHit(envKey: string, hit: SearchHit, query: string): void;
  newChatIn(envKey: string, projectId: string, worktree?: boolean): void;
  openSetting(section: SettingsSectionId, anchor: string): void;
  openFile(envKey: string, conversationId: string, path: string): void;
  runScript(envKey: string, conversationId: string, name: string): void;
};

/* fields lowercased once, title first; hints unsearched */
export type PaletteItem = {
  readonly key: string;
  readonly label: string;
  readonly detail: string;
  readonly search: readonly string[];
  readonly disabled: boolean;
  readonly target: PaletteTarget;
  /* newest first when nothing else decides */
  readonly recency?: number;
};

export type PaletteSection = {
  readonly id: string;
  readonly title: string;
  readonly items: readonly PaletteItem[];
};

export function paletteItem(
  key: string,
  label: string,
  detail: readonly (string | null)[],
  target: PaletteTarget,
  extra: { disabled?: boolean; keywords?: string; recency?: number; hint?: string } = {},
): PaletteItem {
  const details = detail.filter((each): each is string => each !== null && each !== "");

  return {
    key,
    label,
    detail: [...details, extra.hint ?? ""].filter((each) => each !== "").join(" · "),
    search: [label, ...details, extra.keywords ?? ""].map((each) => each.toLowerCase()),
    disabled: extra.disabled ?? false,
    target,
    recency: extra.recency,
  };
}
