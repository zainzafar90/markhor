import type { ReactElement } from "react";

import { useSettingsSaveFailed } from "../../worktrees/settings/worktree-saves.ts";
import { inDesktopApp } from "../../shell/shell-bridge.ts";
import { BackIcon, CaretIcon } from "../../art/icon.tsx";
import { SectionIcon } from "./settings-nav-icon.tsx";
import { SETTINGS_GROUPS, sectionOf, type SettingsSectionId } from "./settings-sections.ts";

/* desktop app only */
function inThisApp(id: SettingsSectionId): boolean {
  return id !== "desktop" || inDesktopApp();
}

/* on a phone it is the first screen */
export function SettingsNav(props: {
  current: SettingsSectionId | null;
  onPick(id: SettingsSectionId): void;
  onClose(): void;
  onRestoreAll(): void;
}): ReactElement {
  const saveFailed = useSettingsSaveFailed();

  return (
    <nav className="settings-nav" aria-label="Settings">
      <button type="button" className="settings-back" onClick={props.onClose}>
        <BackIcon size={14} />
        <span>Back to chats</span>
      </button>
      <h1 className="settings-nav-title">Settings</h1>
      {SETTINGS_GROUPS.map((group) => (
        <div key={group.heading} role="group" aria-label={group.heading}>
          <h2 className="settings-nav-group">{group.heading}</h2>
          <ul className="settings-nav-list">
            {group.sections.filter(inThisApp).map((id) => (
              <li key={id}>
                <button
                  type="button"
                  className="settings-nav-item"
                  aria-current={id === props.current ? "page" : undefined}
                  onClick={() => props.onPick(id)}
                >
                  <SectionIcon id={id} />
                  <span className="settings-nav-label">{sectionOf(id).label}</span>
                  {id === "worktrees" && saveFailed && (
                    <span className="settings-nav-flag">Not saved</span>
                  )}
                  <span className="settings-nav-caret" aria-hidden="true">
                    <CaretIcon size={12} />
                  </span>
                </button>
              </li>
            ))}
          </ul>
        </div>
      ))}
      <button
        type="button"
        className="button small settings-nav-restore"
        onClick={props.onRestoreAll}
      >
        Restore all defaults
      </button>
    </nav>
  );
}
