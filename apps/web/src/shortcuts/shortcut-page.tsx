import { useId, useState, type ReactElement } from "react";

import { ModalDialog } from "../shell/modal-dialog.tsx";
import { actionById } from "./shortcut-actions.ts";
import { ShortcutFixedList } from "./shortcut-fixed-list.tsx";
import { ShortcutPicker } from "./shortcut-picker.tsx";
import { ShortcutResetAll } from "./shortcut-reset-all.tsx";
import { filterRows, groupRows, shortcutRows } from "./shortcut-rows.ts";
import { currentShortcutEnv, useShortcutBindings } from "./use-shortcut-bindings.ts";
import "../styles/shortcut-page.css";

/* every Markhor key in one list; saved at once, on this device only */
export function ShortcutPage(props: { onClose(): void }): ReactElement {
  const searchId = useId();
  const { bindings, problems } = useShortcutBindings();
  const [query, setQuery] = useState("");
  const env = currentShortcutEnv();
  const groups = groupRows(filterRows(shortcutRows(bindings, env), query));
  const unusable = problems.filter((problem) => !actionById(problem.id));

  return (
    <ModalDialog title="Keyboard shortcuts" onClose={props.onClose} wide>
      <p className="form-hint">
        On this device. Click a key, then press the new keys. Esc cancels, Backspace clears.
      </p>
      <label htmlFor={searchId} className="visually-hidden">
        Search shortcuts
      </label>
      <input
        id={searchId}
        type="search"
        className="shortcut-search"
        placeholder="Search by name, group or key"
        value={query}
        onChange={(event) => setQuery(event.target.value)}
      />
      {unusable.length > 0 && (
        <p className="form-error" role="alert">
          Some saved shortcuts could not be used: {unusable.map((each) => each.reason).join("; ")}.
        </p>
      )}
      <div className="shortcut-list">
        {groups.map((each) => (
          <section key={each.group} aria-label={each.group} className="shortcut-group">
            <h3 className="sidebar-section-title">{each.group}</h3>
            {each.rows.map((row) => (
              <ShortcutPicker key={row.action.id} id={row.action.id} />
            ))}
          </section>
        ))}
        <ShortcutFixedList env={env} query={query} />
        {groups.length === 0 && <p className="form-hint">No shortcut matches "{query}".</p>}
      </div>
      <ShortcutResetAll />
    </ModalDialog>
  );
}
