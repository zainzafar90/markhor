import { settingRow } from "./settings-row-spec.ts";

export const NOTIFICATION_ROWS = [
  settingRow("notifications", "Desktop notifications", "alerts banner native"),
  settingRow("notifications", "Phone notifications", "push alerts"),
];

export const VOICE_ROWS = [
  settingRow("voice", "Show the mic button", "dictation composer microphone", async () => {
    const { changeDictationSettings } = await import("../../dictation/use-dictation-settings.ts");
    const { DICTATION_DEFAULTS } = await import("../../dictation/dictation-settings.ts");

    return changeDictationSettings(DICTATION_DEFAULTS);
  }),
  settingRow("voice", "Speech recognition", "dictation dictate speak"),
  settingRow("voice", "Dictation language", "locale speech"),
  settingRow("voice", "Read aloud", "speak speech synthesis"),
  settingRow("voice", "Pause that ends your turn", "silence voice mode send", async () => {
    const { changeVoiceModeSettings } = await import("../../voice/use-voice-mode-settings.ts");
    const { VOICE_MODE_DEFAULTS } = await import("../../voice/voice-mode-settings.ts");

    return changeVoiceModeSettings(VOICE_MODE_DEFAULTS);
  }),
  settingRow("voice", "Play short tones", "sounds beep voice mode"),
];

export const SHORTCUT_ROWS = [
  settingRow("shortcuts", "Keyboard shortcuts", "keys bindings hotkeys keybindings", async () => {
    const { resetAllShortcuts } = await import("../../shortcuts/use-shortcut-bindings.ts");

    return (await resetAllShortcuts()).ok;
  }),
];

export const WORKTREE_ROWS = [
  settingRow("worktrees", "Branch prefix", "branch name markhor"),
  settingRow("worktrees", "Folder", "path directory root"),
  settingRow("worktrees", "Previous folders", "old roots"),
  settingRow("worktrees", "Clean up after merge", "remove delete merged"),
  settingRow("worktrees", "Clean up idle worktrees", "remove delete days stale"),
  settingRow("worktrees", "Files copied into new worktrees", "env gitignore copy"),
  settingRow("worktrees", "Branch from", "base branch"),
  settingRow("worktrees", "New chats start in", "local worktree mode"),
];

export const OTHER_ROWS = [
  settingRow("servers", "Servers this device uses", "connections machines pair remove rename"),
  settingRow("about", "Run setup again", "onboarding first run welcome"),
];
