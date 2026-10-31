import type { MainView } from "../../shell/use-main-view.ts";
import type { SettingsSectionId } from "./settings-sections.ts";

/* what a section needs from the shell */
export type SettingsScope = {
  /* the server and project the section opens on */
  envKey: string | null;
  projectId: string | null;
  /* the open chat, for a terminal sign-in on its own server */
  chat: { id: string; envKey: string } | null;
  showView(view: MainView): void;
  goTo(section: SettingsSectionId): void;
  showTerminal(chatId: string): void;
};
