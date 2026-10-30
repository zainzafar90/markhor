import { useState, type ReactElement } from "react";

import type { MarkhorApi } from "../../api/markhor-api.ts";
import type { AppSession } from "../../app/app-session.ts";
import type {
  SetWorktreeSettings,
  WorktreeSettings,
} from "../../contract/worktree-settings-contract.ts";
import { useWorktreeAction } from "../../worktrees/actions/use-worktree-action.ts";
import {
  draftOf,
  draftProblem,
  hasChange,
  settingsChange,
  type SettingsDraft,
} from "../../worktrees/settings/worktree-settings-draft.ts";
import { SettingsProblem, SettingsRow } from "../page/settings-row.tsx";
import { SettingsSwitch } from "../page/settings-switch.tsx";
import { SettingsTextField } from "../page/settings-text-field.tsx";

const save = (api: MarkhorApi, body: SetWorktreeSettings) => api.setWorktreeSettings(body);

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
  const { state, run } = useWorktreeAction(props.session, save, undefined, { settings: true });
  const draft = draftOf(settings);

  function commit(patch: Partial<SettingsDraft>): void {
    const next = { ...draft, ...patch };
    const refused = draftProblem(next);

    setProblem(refused);

    if (refused === null && hasChange(settingsChange(settings, next))) {
      run(settingsChange(settings, next));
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
      {state.kind === "failed" && <SettingsProblem>{state.message}</SettingsProblem>}
    </>
  );
}
