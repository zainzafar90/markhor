import type { ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import { SETUP_SCRIPT } from "../contract/workspace/project-script-contract.ts";
import type { ScriptDraft } from "./script-rules.ts";
import { useScriptEditor, type SaveState } from "./use-script-editor.ts";
import "../styles/scripts.css";

const SAVE_NOTE: Record<SaveState["kind"], string> = {
  idle: "",
  saving: "Saving…",
  saved: "Saved",
  failed: "",
};

function DraftRow(props: {
  draft: ScriptDraft;
  at: number;
  onChange(patch: Partial<ScriptDraft>): void;
  onRemove(): void;
}): ReactElement {
  const { draft } = props;
  const label = draft.name === "" ? `script ${props.at + 1}` : draft.name;

  return (
    <li className="script-draft">
      <input
        className="script-draft-name"
        aria-label={`Name of ${label}`}
        placeholder="name"
        value={draft.name}
        autoComplete="off"
        spellCheck={false}
        onChange={(event) => props.onChange({ name: event.target.value })}
      />
      <input
        className="script-draft-command"
        aria-label={`Command for ${label}`}
        placeholder="pnpm test"
        value={draft.command}
        autoComplete="off"
        spellCheck={false}
        onChange={(event) => props.onChange({ command: event.target.value })}
      />
      <input
        className="script-draft-timeout"
        aria-label={`Timeout for ${label}, in seconds`}
        type="number"
        inputMode="numeric"
        min={1}
        value={draft.timeout}
        onChange={(event) => props.onChange({ timeout: event.target.value })}
      />
      <button type="button" className="button small quiet" onClick={props.onRemove}>
        Remove
      </button>
    </li>
  );
}

/* its own save; the project form is separate */
export function ScriptEditor(props: { session: AppSession; projectId: string }): ReactElement {
  const editor = useScriptEditor(props.session, props.projectId);
  const { drafts, save } = editor;

  return (
    <fieldset
      className="reference-editor script-editor"
      onKeyDown={(event) => {
        /* Enter saves scripts, not the project form */
        if (event.key === "Enter" && event.target instanceof HTMLInputElement) {
          event.preventDefault();
          editor.submit();
        }
      }}
    >
      <legend>Scripts</legend>
      <p className="form-hint">
        Run in the chat's folder. A script named <code>{SETUP_SCRIPT}</code> runs when a worktree
        chat starts. Timeouts are in seconds.
      </p>
      {editor.loadError && <p className="form-error">Scripts unavailable: {editor.loadError}</p>}
      {drafts === null && !editor.loadError && <p className="form-hint">Loading scripts…</p>}
      {drafts && drafts.length > 0 && (
        <ul className="script-drafts">
          {drafts.map((draft, at) => (
            <DraftRow
              key={at}
              draft={draft}
              at={at}
              onChange={(patch) => editor.change(at, patch)}
              onRemove={() => editor.remove(at)}
            />
          ))}
        </ul>
      )}
      <div className="script-editor-actions">
        <button type="button" className="button quiet" onClick={editor.add} disabled={!drafts}>
          Add script
        </button>
        <button
          type="button"
          className="button"
          onClick={editor.submit}
          disabled={!drafts || save.kind === "saving"}
        >
          Save scripts
        </button>
        <span className="form-hint" aria-live="polite">
          {SAVE_NOTE[save.kind]}
        </span>
      </div>
      {save.kind === "failed" && (
        <p className="form-error" role="alert">
          {save.message}
        </p>
      )}
    </fieldset>
  );
}
