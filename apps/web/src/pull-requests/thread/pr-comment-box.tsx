import { useEffect, useRef, useState, type KeyboardEvent, type ReactElement } from "react";

import { MarkdownText } from "../../markdown/blocks/markdown-text.tsx";
import { Segmented } from "../../ui/segmented.tsx";
import { prBoxKeyAction } from "./pr-comment-keys.ts";
import type { WriteFailure } from "../write/pr-write-copy.ts";
import "../../styles/pr-comment.css";

type Mode = "write" | "preview";

const MODES = [
  { value: "write", label: "Write" },
  { value: "preview", label: "Preview" },
] as const;

export type PrCommentBoxProps = {
  label: string;
  /* the markdown cache slot of this box's preview */
  slot: string;
  text: string;
  postLabel: string;
  /* sending locks the box until host answers */
  sending: boolean;
  offline: boolean;
  failure: WriteFailure | null;
  /* "saved" or a save error line, never both */
  draftNote: string | null;
  draftError: string | null;
  focusOnOpen?: boolean;
  onText(text: string): void;
  onPost(): void;
  onCancel(): void;
  onDiscard?(): void;
};

function Note(props: {
  failure: WriteFailure | null;
  error: string | null;
  note: string | null;
}): ReactElement | null {
  if (props.failure !== null) {
    return (
      <p className="pr-failure" role="alert">
        {props.failure.message}
      </p>
    );
  }

  if (props.error !== null) {
    return (
      <p className="pr-box-note pr-box-warn" role="alert">
        {props.error}
      </p>
    );
  }

  return props.note === null ? null : (
    <p className="pr-box-note" role="status">
      {props.note}
    </p>
  );
}

export function PrCommentBox(props: PrCommentBoxProps): ReactElement {
  const [mode, setMode] = useState<Mode>("write");
  const input = useRef<HTMLTextAreaElement>(null);
  const locked = props.sending || props.offline;
  const empty = props.text.trim() === "";

  useEffect(() => {
    if (props.focusOnOpen === true) {
      input.current?.focus({ preventScroll: true });
    }
  }, [props.focusOnOpen]);

  function onKeyDown(event: KeyboardEvent<HTMLTextAreaElement>): void {
    const action = prBoxKeyAction({
      key: event.key,
      shift: event.shiftKey,
      ctrl: event.ctrlKey,
      meta: event.metaKey,
      alt: event.altKey,
      composing: event.nativeEvent.isComposing || event.keyCode === 229,
    });

    if (action === null) {
      return;
    }

    event.preventDefault();

    if (action === "cancel") {
      props.onCancel();
    } else if (!locked && !empty) {
      props.onPost();
    }
  }

  return (
    <div className="pr-box" aria-busy={props.sending}>
      <Segmented<Mode>
        label={`${props.label} view`}
        options={MODES}
        value={mode}
        onChange={setMode}
      />
      {mode === "write" ? (
        <textarea
          ref={input}
          className="pr-box-input"
          rows={4}
          aria-label={props.label}
          value={props.text}
          readOnly={locked}
          onChange={(event) => props.onText(event.target.value)}
          onKeyDown={onKeyDown}
        />
      ) : (
        <div className="pr-box-preview" aria-label={`${props.label} preview`}>
          {empty ? (
            <p className="panel-muted">Nothing to preview.</p>
          ) : (
            <MarkdownText slot={props.slot} text={props.text} streaming={false} untrusted />
          )}
        </div>
      )}
      <div className="pr-failure-slot">
        <Note failure={props.failure} error={props.draftError} note={props.draftNote} />
      </div>
      {props.offline && (
        <p className="pr-box-note" role="status">
          Offline. Your draft is kept; posting waits until the connection is back.
        </p>
      )}
      <div className="pr-box-actions">
        <button type="button" className="button small quiet" onClick={props.onCancel}>
          Cancel
        </button>
        {props.onDiscard && !empty && (
          <button
            type="button"
            className="button small quiet"
            disabled={props.sending}
            onClick={props.onDiscard}
          >
            Discard draft
          </button>
        )}
        <button
          type="button"
          className="button small primary"
          disabled={locked || empty}
          onClick={props.onPost}
        >
          {props.sending ? "Posting…" : props.postLabel}
        </button>
      </div>
    </div>
  );
}
