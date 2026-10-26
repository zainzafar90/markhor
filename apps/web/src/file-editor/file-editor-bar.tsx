import type { ReactElement } from "react";

import { useShortcutHint } from "../shortcuts/use-shortcut-hint.ts";

export function FileEditorBar(props: {
  dirty: boolean;
  canSave: boolean;
  saving: boolean;
  /* shown briefly after a save lands */
  saved: boolean;
  wrap: boolean;
  onWrap(): void;
  onSave(): void;
  onDone(): void;
}): ReactElement {
  const hint = useShortcutHint("editor.save");

  return (
    <div className="file-viewer-actions fe-bar">
      <button
        type="button"
        className="button primary"
        disabled={!props.canSave}
        aria-keyshortcuts={hint?.aria}
        onClick={props.onSave}
      >
        {props.saving ? "Saving…" : "Save"}
        {props.dirty && <span className="fe-dot" role="img" aria-label="Unsaved changes" />}
      </button>
      <button type="button" className="button" onClick={props.onDone}>
        {props.dirty ? "Close editor" : "Done"}
      </button>
      <button type="button" className="button" aria-pressed={props.wrap} onClick={props.onWrap}>
        Wrap
      </button>
      <span className="panel-muted" role="status" aria-live="polite">
        {props.saved ? "Saved" : ""}
      </span>
    </div>
  );
}
