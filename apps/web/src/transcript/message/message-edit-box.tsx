import {
  useState,
  type FormEvent,
  type KeyboardEvent,
  type ReactElement,
  type ReactNode,
} from "react";

import { editKeyAction, editSendBlock } from "./message-edit-keys.ts";
import "../../styles/message-edit.css";

/* own state: never touch composer draft */
export function MessageEditBox(props: {
  initial: string;
  label: string;
  sendLabel: string;
  cancelLabel?: string;
  busy: boolean;
  error: string | null;
  /* new files: tiles above the text, picker in the bar */
  files?: { above: ReactNode; picker: ReactNode };
  onChange?(text: string): void;
  onSend(text: string): void;
  onCancel(): void;
}): ReactElement {
  const [text, setText] = useState(props.initial);
  const blocked = editSendBlock(text);

  function send(): void {
    if (blocked === null && !props.busy) {
      props.onSend(text);
    }
  }

  function onKeyDown(event: KeyboardEvent<HTMLTextAreaElement>): void {
    const action = editKeyAction(event.nativeEvent);

    if (action === null) {
      return;
    }

    event.preventDefault();

    if (action === "cancel") {
      props.onCancel();
    } else {
      send();
    }
  }

  function onSubmit(event: FormEvent): void {
    event.preventDefault();
    send();
  }

  return (
    <form className="message-edit" onSubmit={onSubmit}>
      <textarea
        className="message-edit-input"
        aria-label={props.label}
        value={text}
        readOnly={props.busy}
        autoFocus
        onFocus={(event) => {
          const end = event.currentTarget.value.length;

          event.currentTarget.setSelectionRange(end, end);
        }}
        onChange={(event) => {
          setText(event.target.value);
          props.onChange?.(event.target.value);
        }}
        onKeyDown={onKeyDown}
      />
      {props.files?.above}
      {props.error !== null && (
        <p className="message-error" role="alert">
          {props.error}
        </p>
      )}
      <div className="message-edit-bar">
        {props.files?.picker}
        {blocked !== null && <span className="message-edit-hint">{blocked}</span>}
        <button type="button" className="button small quiet" onClick={props.onCancel}>
          {props.cancelLabel ?? "Cancel"}
        </button>
        <button
          type="submit"
          className="button small primary"
          aria-disabled={blocked !== null || props.busy || undefined}
          aria-keyshortcuts="Meta+Enter Control+Enter"
          title={blocked ?? "Send (Cmd or Ctrl + Enter)"}
        >
          {props.sendLabel}
        </button>
      </div>
    </form>
  );
}
