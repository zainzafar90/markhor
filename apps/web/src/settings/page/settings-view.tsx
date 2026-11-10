import { useEffect, useState, type ReactElement } from "react";

import { BackIcon } from "../../art/icon.tsx";
import { ChromeNav } from "../../shell/chrome-nav.tsx";
import { inMacApp } from "../../shell/shell-bridge.ts";
import { useDrawerScope } from "../../shell/use-shell-width.ts";
import { settingsView } from "../../shell/use-main-view.ts";
import { clearRowAim } from "../registry/settings-row-aim.ts";
import { canRestore } from "../registry/settings-registry.ts";
import type { SettingsScope } from "./settings-scope.ts";
import { SettingsNav } from "./settings-nav.tsx";
import { SettingsPreview } from "./preview/settings-preview.tsx";
import { SettingsRestoreDialog } from "./restore/settings-restore-dialog.tsx";
import { storageNotice } from "./scope/settings-storage-notice.ts";
import { SettingsSectionBody } from "./settings-section-body.tsx";
import { hasPreview, sectionOf, type SettingsSectionId } from "./settings-sections.ts";
import { useSettingsEscape } from "./use-settings-escape.ts";
import "./settings-view.css";

type Props = {
  section: SettingsSectionId | null;
  scope: SettingsScope;
  onClose(): void;
};

export function SettingsView(props: Props): ReactElement {
  const { section, scope } = props;
  const phone = useDrawerScope() === "phone";
  const shown = phone && section === null ? "list" : "page";
  const active = sectionOf(section);
  const notice = storageNotice(active.id, scope);
  /* null: closed; "all" or the open section */
  const [restoring, setRestoring] = useState<SettingsSectionId | "all" | null>(null);
  /* bumps remount the section so rows re-read */
  const [restored, setRestored] = useState(0);

  useSettingsEscape(props.onClose);
  useEffect(() => clearRowAim, []);

  return (
    <div className="settings-page" data-shown={shown}>
      {inMacApp() && (
        <div className="settings-chrome" data-tauri-drag-region="deep">
          <ChromeNav />
        </div>
      )}
      <SettingsNav
        current={phone ? section : active.id}
        onPick={(id) => scope.showView(settingsView(id, scope))}
        onClose={props.onClose}
        onRestoreAll={() => setRestoring("all")}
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
            <div className="settings-head-line">
              <h2 className="settings-title">{active.label}</h2>
              {canRestore(active.id) && (
                <button
                  type="button"
                  className="button small"
                  onClick={() => setRestoring(active.id)}
                >
                  Restore defaults
                </button>
              )}
            </div>
            <p className="settings-about">{active.about}</p>
            {notice !== null && <p className="settings-about">{notice}</p>}
          </header>
          {hasPreview(active.id) && <SettingsPreview />}
          <SettingsSectionBody key={`${active.id}:${restored}`} id={active.id} scope={scope} />
        </div>
      </div>
      {restoring !== null && (
        <SettingsRestoreDialog
          section={restoring === "all" ? null : restoring}
          onClose={() => setRestoring(null)}
          onRestored={() => setRestored((count) => count + 1)}
        />
      )}
    </div>
  );
}
