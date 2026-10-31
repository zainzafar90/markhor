import type { ReactElement } from "react";

import { BackIcon } from "../../art/icon.tsx";
import { ChromeNav } from "../../shell/chrome-nav.tsx";
import { inMacApp } from "../../shell/shell-bridge.ts";
import { useSidebarHidden } from "../../shell/sidebar-collapse.ts";
import { useDrawerScope } from "../../shell/use-shell-width.ts";
import { settingsView } from "../../shell/use-main-view.ts";
import type { SettingsScope } from "./settings-scope.ts";
import { SettingsNav } from "./settings-nav.tsx";
import { SettingsSectionBody } from "./settings-section-body.tsx";
import { sectionOf, type SettingsSectionId } from "./settings-sections.ts";
import { useSettingsEscape } from "./use-settings-escape.ts";
import "./settings-view.css";

type Props = {
  section: SettingsSectionId | null;
  scope: SettingsScope;
  onClose(): void;
};

/* replaces the chat area; a phone shows the list, then one page */
export function SettingsView(props: Props): ReactElement {
  const { section, scope } = props;
  const phone = useDrawerScope() === "phone";
  const shown = phone && section === null ? "list" : "page";
  const active = sectionOf(section);
  const hidden = useSidebarHidden();

  useSettingsEscape(props.onClose);

  return (
    <div className="settings-page" data-shown={shown}>
      {inMacApp() && hidden && (
        <div className="settings-chrome" data-tauri-drag-region="deep">
          <ChromeNav />
        </div>
      )}
      <SettingsNav
        current={phone ? section : active.id}
        onPick={(id) => scope.showView(settingsView(id, scope))}
        onClose={props.onClose}
      />
      <div className="settings-scroll">
        <div className="settings-column">
          {phone && (
            <button
              type="button"
              className="settings-back settings-back-list"
              onClick={() => scope.showView(settingsView(null))}
            >
              <BackIcon size={14} />
              <span>Settings</span>
            </button>
          )}
          <header className="settings-head">
            <h2 className="settings-title">{active.label}</h2>
            <p className="settings-about">{active.about}</p>
          </header>
          <SettingsSectionBody key={active.id} id={active.id} scope={scope} />
        </div>
      </div>
    </div>
  );
}
