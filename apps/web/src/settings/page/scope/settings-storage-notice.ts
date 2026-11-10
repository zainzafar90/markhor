import type { SettingsScope } from "../settings-scope.ts";
import type { SettingsSectionId } from "../settings-sections.ts";

const ON_SERVER: readonly SettingsSectionId[] = ["worktrees", "agents"];
const NO_SETTINGS: readonly SettingsSectionId[] = ["about"];

/* null where the section holds no saved settings */
export function storageNotice(id: SettingsSectionId, scope: SettingsScope): string | null {
  if (NO_SETTINGS.includes(id)) {
    return null;
  }

  if (!ON_SERVER.includes(id)) {
    return "Saved on this device only.";
  }

  return scope.envKey === null
    ? "Saved on the server, shared by every device that uses it."
    : "Saved on the selected server, shared by every device that uses it.";
}
