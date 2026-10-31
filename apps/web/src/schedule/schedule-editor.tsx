import { useId, type FormEvent, type ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import { SettingsSwitch } from "../settings/page/settings-switch.tsx";
import { ModalDialog } from "../shell/modal-dialog.tsx";
import { invalidProps, ScheduleField } from "./schedule-field.tsx";
import { ScheduleHostNote } from "./schedule-host-note.tsx";
import { ScheduleTargetFields } from "./schedule-target-fields.tsx";
import { ScheduleWhenFields } from "./schedule-when-fields.tsx";
import { useScheduleEditor, type EditorTarget } from "./use-schedule-editor.ts";
import type { ScheduleNames } from "./use-schedule-names.ts";
import "../styles/schedule-editor.css";

export function ScheduleEditor(props: {
  session: AppSession;
  target: EditorTarget;
  names: ScheduleNames;
  onClose(): void;
}): ReactElement {
  const { session, target } = props;
  const editor = useScheduleEditor(session, target, props.onClose);
  const { form, errors, command } = editor;
  const nameId = useId();
  const promptId = useId();
  const busy = command.state.kind === "pending";
  const editing = target.kind === "edit";

  function submit(event: FormEvent): void {
    event.preventDefault();
    editor.submit();
  }

  return (
    <ModalDialog
      title={editing ? "Edit scheduled task" : "New scheduled task"}
      wide
      onClose={props.onClose}
    >
      <form className="project-form schedule-form" noValidate onSubmit={submit}>
        <ScheduleField id={nameId} label="Name" error={errors["name"]}>
          <input
            id={nameId}
            value={form.name}
            autoComplete="off"
            autoFocus
            placeholder="Morning CI check"
            onChange={(event) => editor.change({ name: event.target.value })}
            {...invalidProps(errors["name"], nameId)}
          />
        </ScheduleField>
        <ScheduleField
          id={promptId}
          label="Prompt"
          error={errors["prompt"]}
          hint="Sent as if you typed it."
        >
          <textarea
            id={promptId}
            rows={4}
            value={form.prompt}
            placeholder="Check CI on main and summarise any failures."
            onChange={(event) => editor.change({ prompt: event.target.value })}
            {...invalidProps(errors["prompt"], promptId)}
          />
        </ScheduleField>
        <ScheduleWhenFields form={form} errors={errors} onChange={editor.change} />
        <ScheduleTargetFields
          form={form}
          errors={errors}
          onChange={editor.change}
          session={session}
          names={props.names}
        />
        {!editing && (
          <label className="modal-check">
            Start running as soon as it is saved
            <SettingsSwitch
              label="Start running as soon as it is saved"
              checked={form.enabled}
              onChange={(next) => editor.change({ enabled: next })}
            />
          </label>
        )}
        <ScheduleHostNote envLabel={session.environment.label} />
        {editor.notice && (
          <p className="form-hint" role="status">
            {editor.notice}
          </p>
        )}
        {command.state.kind === "failed" && (
          <p className="form-error" role="alert">
            {command.state.message}
          </p>
        )}
        <div className="modal-actions">
          <button type="button" className="button" onClick={props.onClose}>
            Cancel
          </button>
          <button type="submit" className="button primary" disabled={busy}>
            {busy ? "Saving…" : "Save task"}
          </button>
        </div>
      </form>
    </ModalDialog>
  );
}
