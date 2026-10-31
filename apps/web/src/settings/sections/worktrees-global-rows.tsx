import { useQueryClient } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";

import type { AppSession } from "../../app/app-session.ts";
import type { WorktreeSettings } from "../../contract/worktree-settings-contract.ts";
import {
  draftChange,
  draftOf,
  draftProblem,
  hasChange,
  withChange,
  type SettingsDraft,
} from "../../worktrees/settings/worktree-settings-draft.ts";
import {
  sendSettings,
  settingsSaveKey,
  settingsSaves,
  useSaveSlot,
} from "../../worktrees/settings/worktree-saves.ts";
import { SettingsProblem, SettingsRow } from "../page/settings-row.tsx";
import { SettingsSwitch } from "../page/settings-switch.tsx";
import { SettingsTextField } from "../page/settings-text-field.tsx";

function PreviousFolders(props: { roots: readonly string[] }): ReactElement | null {
  if (props.roots.length === 0) {
    return null;
  }

  return (
    <SettingsRow
      title="Previous folders"
      note="Worktrees already there stay managed and are still listed."
      stacked
    >
      <ul className="settings-paths-list">
        {props.roots.map((root) => (
          <li key={root} className="settings-path">
            {root}
          </li>
        ))}
      </ul>
    </SettingsRow>
  );
}

/* every row saves the moment it changes; owners only, and the server checks too */
export function WorktreeGlobalRows(props: {
  session: AppSession;
  settings: WorktreeSettings;
  readOnly: boolean;
}): ReactElement {
  const { settings, readOnly } = props;
  const [problem, setProblem] = useState<string | null>(null);
  const client = useQueryClient();
  const key = settingsSaveKey(props.session);
  const slot = useSaveSlot(settingsSaves, key);
  const draft = withChange(withChange(draftOf(settings), slot.inflight ?? {}), slot.queued ?? {});

  /* edits diff against what is already on its way, not the stale server copy */
  function commit(patch: Partial<SettingsDraft>): void {
    const next = { ...draft, ...patch };
    const refused = draftProblem(next);
    const change = draftChange(draft, next);

    setProblem(refused);

    if (refused === null && hasChange(change)) {
      settingsSaves.save(key, change, sendSettings(props.session, client));
    }
  }

  return (
    <>
      <SettingsRow
        title="Branch prefix"
        note="New worktree branches start with this. Empty goes back to markhor/."
      >
        <SettingsTextField
          label="Branch prefix"
          value={draft.prefix}
          mono
          disabled={readOnly}
          onCommit={(prefix) => commit({ prefix })}
        />
      </SettingsRow>
      <SettingsRow
        title="Folder"
        note="Absolute path, or start with ~. Empty keeps worktrees inside each project."
      >
        <SettingsTextField
          label="Worktrees folder"
          value={draft.root}
          placeholder="Inside each project"
          mono
          wide
          disabled={readOnly}
          onCommit={(root) => commit({ root })}
        />
        {draft.root !== "" && (
          <button
            type="button"
            className="button small"
            disabled={readOnly}
            onClick={() => commit({ root: "" })}
          >
            Reset
          </button>
        )}
      </SettingsRow>
      <PreviousFolders roots={settings.previous_roots} />
      <SettingsRow
        title="Clean up after merge"
        note="Remove a worktree once its branch is merged and nothing is at risk."
      >
        <SettingsSwitch
          label="Clean up after merge"
          checked={draft.afterMerge}
          disabled={readOnly}
          onChange={(afterMerge) => commit({ afterMerge })}
        />
      </SettingsRow>
      <SettingsRow
        title="Clean up idle worktrees"
        note="Remove worktrees nobody touched for this long. Empty turns it off."
      >
        <SettingsTextField
          label="Idle days"
          value={draft.idle}
          placeholder="Off"
          numeric
          width={72}
          disabled={readOnly}
          onCommit={(idle) => commit({ idle })}
        />
        <span className="settings-unit">days</span>
      </SettingsRow>
      {problem !== null && <SettingsProblem>{problem}</SettingsProblem>}
      {slot.error !== null && <SettingsProblem>{slot.error}</SettingsProblem>}
    </>
  );
}
