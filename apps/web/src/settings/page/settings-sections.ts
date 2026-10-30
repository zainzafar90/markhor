export const SETTINGS_SECTIONS = [
  { id: "general", label: "General", about: "Defaults for new chats, files and the chat view." },
  { id: "appearance", label: "Appearance", about: "How Markhor looks on this device." },
  { id: "notifications", label: "Notifications", about: "When Markhor tells you a run needs you." },
  { id: "voice", label: "Voice and dictation", about: "Speak to Markhor instead of typing." },
  { id: "shortcuts", label: "Shortcuts", about: "Every Markhor key, saved on this device." },
  { id: "worktrees", label: "Worktrees", about: "Where worktrees live and when they go." },
  { id: "servers", label: "Servers and devices", about: "The machines this device uses." },
  { id: "agents", label: "Agents", about: "Agent CLIs on a server." },
  { id: "about", label: "About", about: "This build and first-run setup." },
] as const;

export type SettingsSectionId = (typeof SETTINGS_SECTIONS)[number]["id"];

export type SettingsSection = (typeof SETTINGS_SECTIONS)[number];

/* empty or unknown: none chosen, a phone shows the list */
export function parseSection(value: string): SettingsSectionId | null {
  return SETTINGS_SECTIONS.find((section) => section.id === value)?.id ?? null;
}

export function sectionOf(id: SettingsSectionId | null): SettingsSection {
  return SETTINGS_SECTIONS.find((section) => section.id === id) ?? SETTINGS_SECTIONS[0];
}
