import { useId, useState, type ReactElement } from "react";

import { isTouchOnly } from "../../file-links/touch-device.ts";
import { actionById } from "../../shortcuts/shortcut-actions.ts";
import { ShortcutFixedList } from "../../shortcuts/shortcut-fixed-list.tsx";
import { ShortcutPicker } from "../../shortcuts/shortcut-picker.tsx";
import { ShortcutResetAll } from "../../shortcuts/shortcut-reset-all.tsx";
import { filterRows, groupRows, shortcutRows } from "../../shortcuts/shortcut-rows.ts";
import {
  currentShortcutEnv,
  useShortcutBindings,
} from "../../shortcuts/use-shortcut-bindings.ts";
import { SettingsGroup, SettingsProblem, SettingsRow } from "../page/settings-row.tsx";
import "./shortcuts-section.css";

/* every Markhor key in one list; saved at once, on this device only */
export function ShortcutsSection(): ReactElement {
  const searchId = useId();
  const { bindings, problems } = useShortcutBindings();
  const [query, setQuery] = useState("");
  const env = currentShortcutEnv();
  const groups = groupRows(filterRows(shortcutRows(bindings, env), query));
  const unusable = problems.filter((problem) => !actionById(problem.id));

  /* a phone has no keyboard; an iPad with one still gets the list */
  if (isTouchOnly()) {
    return (
      <SettingsGroup>
        <SettingsRow
          title="Keyboard shortcuts"
          note="They need a hardware keyboard. Connect one to edit them."
        />
      </SettingsGroup>
    );
  }

  return (
    <>
      <div className="settings-search">
        <label htmlFor={searchId} className="visually-hidden">
          Search shortcuts
        </label>
        <input
          id={searchId}
          type="search"
          className="settings-input"
          data-wide="true"
          placeholder="Search by name, group or key"
          value={query}
          onChange={(event) => setQuery(event.target.value)}
        />
        <p className="settings-note">
          Click a key, then press the new keys. Esc cancels, Backspace clears.
        </p>
      </div>
      {unusable.length > 0 && (
        <SettingsProblem>
          Some saved shortcuts could not be used: {unusable.map((each) => each.reason).join("; ")}.
        </SettingsProblem>
      )}
      {groups.map((each) => (
        <SettingsGroup key={each.group} title={each.group}>
          {each.rows.map((row) => (
            <ShortcutPicker key={row.action.id} id={row.action.id} />
          ))}
        </SettingsGroup>
      ))}
      <ShortcutFixedList env={env} query={query} />
      {groups.length === 0 && <p className="settings-note">No shortcut matches "{query}".</p>}
      <ShortcutResetAll />
    </>
  );
}
