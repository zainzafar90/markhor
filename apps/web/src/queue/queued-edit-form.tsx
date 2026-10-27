import type { FormEvent, KeyboardEvent, ReactElement } from "react";

/* the edit box of a queued row */
export function QueuedEditForm(props: {
  draft: string;
  busy: boolean;
  onChange(text: string): void;
  onCancel(): void;
  onSave(event?: FormEvent): void;
  onKeyDown(event: KeyboardEvent<HTMLTextAreaElement>): void;
}): ReactElement {
  return (
    <form className="queued-edit" onSubmit={props.onSave}>
      <textarea
        className="queued-edit-input"
        aria-label="Edit queued message"
        value={props.draft}
        autoFocus
        onFocus={(event) => event.currentTarget.select()}
        onChange={(event) => props.onChange(event.target.value)}
        onKeyDown={props.onKeyDown}
      />
      <div className="queued-edit-bar">
        <button type="button" className="button small quiet" onClick={props.onCancel}>
          Cancel
        </button>
        <button type="submit" className="button small primary" disabled={props.busy}>
          Save
        </button>
      </div>
    </form>
  );
}
