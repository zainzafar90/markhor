import type { ReactElement } from "react";

import { useSettingsSaveFailed } from "../../worktrees/settings/worktree-saves.ts";
import { BackIcon, CaretIcon } from "../../art/icon.tsx";
import { SETTINGS_SECTIONS, type SettingsSectionId } from "./settings-sections.ts";

/* on a phone it is the first screen */
export function SettingsNav(props: {
  current: SettingsSectionId | null;
  onPick(id: SettingsSectionId): void;
  onClose(): void;
}): ReactElement {
  const saveFailed = useSettingsSaveFailed();

  return (
    <nav className="settings-nav" aria-label="Settings">
      <button type="button" className="settings-back" onClick={props.onClose}>
        <BackIcon size={14} />
        <span>Back to chats</span>
      </button>
      <h1 className="settings-nav-title">Settings</h1>
      <ul className="settings-nav-list">
        {SETTINGS_SECTIONS.map((section) => (
          <li key={section.id}>
            <button
              type="button"
              className="settings-nav-item"
              aria-current={section.id === props.current ? "page" : undefined}
              onClick={() => props.onPick(section.id)}
            >
              <span>{section.label}</span>
              {section.id === "worktrees" && saveFailed && (
                <span className="settings-nav-flag">Not saved</span>
              )}
              <span className="settings-nav-caret" aria-hidden="true">
                <CaretIcon size={12} />
              </span>
            </button>
          </li>
        ))}
      </ul>
    </nav>
  );
}
