import { useState, type KeyboardEvent, type ReactElement } from "react";

import { editChanges, editConflict, editProblem } from "./pr-manage-model.ts";
import { usePrScope } from "../pane/pr-scope.ts";
import type { PrWriter } from "./pr-write-state.ts";

export function PrEditPanel(props: { writer: PrWriter; onClose(): void }): ReactElement {
  const scope = usePrScope();
  const { header } = scope.detail;
  const { writer } = props;
  const [opened] = useState(header);
  const [title, setTitle] = useState(header.title);
  const [body, setBody] = useState(header.body);
  const [problem, setProblem] = useState<string | null>(null);
  const sending = writer.state.kind === "sending";
  const locked = sending || !scope.online;

  async function save(): Promise<void> {
    const changes = editChanges(opened, title, body);
    const refused = editProblem(title) ?? editConflict(opened, header, changes);

    setProblem(refused);

    if (refused !== null) {
      return;
    }

    if (changes.title === null && changes.body === null) {
      props.onClose();

      return;
    }

    if (await writer.send({ kind: "edit", ...changes }, scope.head)) {
      props.onClose();
    }
  }

  function onKeyDown(event: KeyboardEvent<HTMLFormElement>): void {
    if (event.key === "Escape" && !sending) {
      event.preventDefault();
      props.onClose();
    }

    if (event.key === "Enter" && (event.metaKey || event.ctrlKey) && !locked) {
      event.preventDefault();
      void save();
    }
  }

  return (
    <form
      className="pr-edit"
      aria-label="Edit pull request"
      onKeyDown={onKeyDown}
      onSubmit={(event) => {
        event.preventDefault();
        void save();
      }}
    >
      <label className="pr-edit-field">
        <span className="label">Title</span>
        <input
          autoFocus
          value={title}
          disabled={locked}
          maxLength={256}
          onChange={(event) => setTitle(event.target.value)}
        />
      </label>
      <label className="pr-edit-field">
        <span className="label">Description</span>
        <textarea
          rows={8}
          value={body}
          disabled={locked}
          readOnly={opened.body_cut}
          onChange={(event) => setBody(event.target.value)}
        />
      </label>
      {opened.body_cut && (
        <p className="message-hint">The description is too long to edit here. Edit it on GitHub.</p>
      )}
      <div className="pr-failure-slot">
        {problem !== null && (
          <p role="alert" className="message-error">
            {problem}
          </p>
        )}
      </div>
      <div className="pr-edit-actions">
        <button type="button" className="button small" disabled={sending} onClick={props.onClose}>
          Cancel
        </button>
        <button type="submit" className="button small primary" disabled={locked}>
          {sending ? "Saving…" : "Save"}
        </button>
      </div>
    </form>
  );
}
