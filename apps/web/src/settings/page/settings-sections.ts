export const SETTINGS_SECTIONS = [
  { id: "general", label: "General", about: "Defaults for new chats, files and the chat view." },
  { id: "appearance", label: "Appearance", about: "How Markhor looks on this device." },
  { id: "notifications", label: "Notifications", about: "When Markhor tells you a run needs you." },
  { id: "browser", label: "Browser", about: "How the preview browser opens." },
  { id: "voice", label: "Voice and dictation", about: "Speak to Markhor instead of typing." },
  { id: "desktop", label: "Desktop app", about: "Quit, spelling and a shortcut, on this Mac." },
  { id: "shortcuts", label: "Shortcuts", about: "Every Markhor key." },
  { id: "worktrees", label: "Worktrees", about: "Where worktrees live and when they go." },
  { id: "servers", label: "Servers and devices", about: "The machines this device uses." },
  { id: "schedules", label: "Schedules", about: "Tasks that run on a server by themselves." },
  { id: "agents", label: "Agents", about: "Agent CLIs on a server." },
  { id: "about", label: "About", about: "Versions, updates and first-run setup." },
] as const;

export type SettingsSectionId = (typeof SETTINGS_SECTIONS)[number]["id"];

type SettingsSection = (typeof SETTINGS_SECTIONS)[number];

export const SETTINGS_GROUPS: readonly {
  heading: string;
  sections: readonly SettingsSectionId[];
}[] = [
  {
    heading: "Preferences",
    sections: [
      "general",
      "appearance",
      "notifications",
      "voice",
      "browser",
      "shortcuts",
      "desktop",
    ],
  },
  { heading: "Code", sections: ["worktrees", "agents", "schedules"] },
  { heading: "Connections", sections: ["servers"] },
  { heading: "Markhor", sections: ["about"] },
];

/* sections that show how a change will look */
const PREVIEW_SECTIONS: readonly SettingsSectionId[] = ["appearance"];

export function hasPreview(id: SettingsSectionId): boolean {
  return PREVIEW_SECTIONS.includes(id);
}

/* empty or unknown: none chosen; phone lists */
export function parseSection(value: string): SettingsSectionId | null {
  return SETTINGS_SECTIONS.find((section) => section.id === value)?.id ?? null;
}

export function sectionOf(id: SettingsSectionId | null): SettingsSection {
  return SETTINGS_SECTIONS.find((section) => section.id === id) ?? SETTINGS_SECTIONS[0];
}
