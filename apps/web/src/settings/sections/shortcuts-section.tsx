import { useQuery } from "@tanstack/react-query";
import { useId, useState, type ReactElement } from "react";

import { useAppSession } from "../../app/app-context.tsx";
import { sessionFor, useEnvironments } from "../../environments/environments-context.tsx";
import { projectScriptsQuery } from "../../scripts/script-queries.ts";
import { scriptAction, scriptActionId } from "../../scripts/hotkey/shortcut-script-action.ts";
import type { SettingsScope } from "../page/settings-scope.ts";
import { isTouchOnly } from "../../file-links/touch-device.ts";
import { slotAction } from "../../shortcuts/shortcut-actions.ts";
import { ShortcutFixedList } from "../../shortcuts/shortcut-fixed-list.tsx";
import { ShortcutPicker } from "../../shortcuts/shortcut-picker.tsx";
import { ShortcutResetAll } from "../../shortcuts/shortcut-reset-all.tsx";
import { filterRows, groupRows, shortcutRows } from "../../shortcuts/shortcut-rows.ts";
import { currentShortcutEnv, useShortcutBindings } from "../../shortcuts/use-shortcut-bindings.ts";
import { SettingsGroup, SettingsProblem, SettingsRow } from "../page/settings-row.tsx";
import "./shortcuts-section.css";

/* saved at once, on this device only */
export function ShortcutsSection(props: { scope: SettingsScope }): ReactElement {
  const environments = useEnvironments();
  const current = useAppSession();
  const session = sessionFor(environments, props.scope.envKey ?? "") ?? current;
  const scripts = useQuery({
    ...projectScriptsQuery(session, props.scope.projectId),
    enabled: props.scope.projectId !== null,
  });
  const extra = (scripts.data ?? []).flatMap(
    (script) => scriptAction(scriptActionId(script.name)) ?? [],
  );
  const searchId = useId();
  const { bindings, problems } = useShortcutBindings();
  const [query, setQuery] = useState("");
  const env = currentShortcutEnv();
  const groups = groupRows(filterRows(shortcutRows(bindings, env, extra), query));
  const unusable = problems.filter((problem) => !slotAction(problem.id));

  /* iPad with a keyboard still gets the list */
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
