import { useQueryClient } from "@tanstack/react-query";
import { useId, useState, type FormEvent, type ReactElement } from "react";

import type { ZenroApi } from "../../api/zenro-api.ts";
import type { AppSession } from "../../app/app-session.ts";
import type {
  SetWorktreeSettings,
  WorktreeSettings,
} from "../../contract/worktree-settings-contract.ts";
import {
  draftOf,
  draftProblem,
  hasChange,
  settingsChange,
  type SettingsDraft,
} from "./worktree-settings-draft.ts";
import { useWorktreeAction } from "../actions/use-worktree-action.ts";
import { worktreeSettingsKey } from "../worktree-queries.ts";
import "./worktree-settings.css";
import "../worktree-fields.css";

const save = (api: ZenroApi, body: SetWorktreeSettings) => api.setWorktreeSettings(body);

function TextField(props: {
  label: string;
  hint: string;
  value: string;
  placeholder?: string;
  mono?: boolean;
  onChange(value: string): void;
}): ReactElement {
  const id = useId();

  return (
    <div className="form-field">
      <label htmlFor={id}>{props.label}</label>
      <input
        id={id}
        className={props.mono ? "mono" : undefined}
        value={props.value}
        placeholder={props.placeholder}
        spellCheck={false}
        autoComplete="off"
        autoCapitalize="none"
        onChange={(event) => props.onChange(event.target.value)}
      />
      <p className="form-hint">{props.hint}</p>
    </div>
  );
}

function PreviousRoots(props: { roots: readonly string[] }): ReactElement | null {
  if (props.roots.length === 0) {
    return null;
  }

  return (
    <div className="form-field">
      <span className="label">Previous folders</span>
      <ul className="wt-roots">
        {props.roots.map((root) => (
          <li key={root} className="panel-path">
            {root}
          </li>
        ))}
      </ul>
      <p className="form-hint">Worktrees already there stay managed and are still listed.</p>
    </div>
  );
}

/* owners edit; the server enforces it too */
export function WorktreeSettingsForm(props: {
  session: AppSession;
  settings: WorktreeSettings;
}): ReactElement {
  const queryClient = useQueryClient();
  const checkId = useId();
  const { settings } = props;
  const [draft, setDraft] = useState<SettingsDraft>(() => draftOf(settings));
  const done = () =>
    void queryClient.invalidateQueries({
      queryKey: worktreeSettingsKey(props.session.environment.key),
    });
  const { state, run } = useWorktreeAction(props.session, save, done);
  const change = settingsChange(settings, draft);
  const problem = draftProblem(draft);
  const patch = (next: Partial<SettingsDraft>) => setDraft({ ...draft, ...next });

  function submit(event: FormEvent): void {
    event.preventDefault();

    if (problem === null && hasChange(change)) {
      run(change);
    }
  }

  return (
    <form className="project-form" onSubmit={submit}>
      <TextField
        label="Branch prefix"
        hint="New worktree branches start with this. Empty goes back to zenro/."
        value={draft.prefix}
        mono
        onChange={(prefix) => patch({ prefix })}
      />
      <TextField
        label="Worktrees folder"
        hint="Absolute path, or start with ~. Empty keeps them inside each project."
        value={draft.root}
        placeholder="Inside each project"
        mono
        onChange={(root) => patch({ root })}
      />
      <PreviousRoots roots={settings.previous_roots} />
      <fieldset className="wt-rules">
        <legend className="label">Cleanup rules</legend>
        <label className="modal-check" htmlFor={checkId}>
          <input
            id={checkId}
            type="checkbox"
            checked={draft.afterMerge}
            onChange={(event) => patch({ afterMerge: event.target.checked })}
          />
          <span>
            After merge
            <span className="muted">
              {" "}
              — remove once the branch is merged and nothing is at risk
            </span>
          </span>
        </label>
        <TextField
          label="Idle days"
          hint="Remove worktrees nobody touched for this many days. Empty turns it off."
          value={draft.idle}
          placeholder="Off"
          onChange={(idle) => patch({ idle })}
        />
      </fieldset>
      {problem && (
        <p className="form-error" role="alert">
          {problem}
        </p>
      )}
      {state.kind === "failed" && (
        <p className="form-error" role="alert">
          {state.message}
        </p>
      )}
      <div className="modal-actions">
        {state.kind === "done" && !hasChange(change) && (
          <span className="muted" role="status">
            Saved
          </span>
        )}
        <button
          type="submit"
          className="button primary"
          disabled={problem !== null || !hasChange(change) || state.kind === "busy"}
        >
          {state.kind === "busy" ? "Saving…" : "Save"}
        </button>
      </div>
    </form>
  );
}
