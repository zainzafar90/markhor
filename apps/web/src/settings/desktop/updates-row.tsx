import type { ReactElement } from "react";

import { SettingsRow } from "../page/settings-row.tsx";
import { ACTION_LABEL, updateAction, updateNote } from "./desktop-updates.ts";
import { useUpdates } from "./use-updates.ts";

export function UpdatesRow(): ReactElement | null {
  const { state, act } = useUpdates();

  if (state === null) {
    return null;
  }

  const action = updateAction(state);

  return (
    <SettingsRow title="Updates" note={updateNote(state)}>
      {action !== null && (
        <button type="button" className="button small" onClick={act}>
          {ACTION_LABEL[action]}
        </button>
      )}
    </SettingsRow>
  );
}
