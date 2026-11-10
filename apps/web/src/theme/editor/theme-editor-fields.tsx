import type { ReactElement } from "react";

import type { ThemeColors, ThemeRole } from "../theme-roles.ts";
import { pickerValue, roleGroups, roleLabel, withAlpha } from "./theme-editor-model.ts";
import "./theme-editor.css";

const GROUPS = roleGroups();

/* one native colour input per role */
export function ThemeEditorFields(props: {
  colors: ThemeColors;
  onChange(role: ThemeRole, value: string): void;
}): ReactElement {
  return (
    <div className="theme-editor-fields">
      {GROUPS.map((group) => (
        <fieldset key={group.title} className="theme-editor-group">
          <legend>{group.title}</legend>
          {group.roles.map((role) => (
            <label key={role} className="theme-editor-role">
              <input
                type="color"
                value={pickerValue(props.colors[role])}
                onChange={(event) =>
                  props.onChange(role, withAlpha(props.colors[role], event.target.value))
                }
              />
              <span>{roleLabel(role)}</span>
            </label>
          ))}
        </fieldset>
      ))}
    </div>
  );
}
