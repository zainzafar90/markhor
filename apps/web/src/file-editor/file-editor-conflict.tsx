import { useState, type ReactElement } from "react";

import type { SaveBase } from "./file-editor-model.ts";
import { FileEditorCompare } from "./file-editor-compare.tsx";

type Ask = "reload" | "overwrite" | null;

const COPY = {
  conflict:
    "This file changed on disk since you opened it. Nothing was saved and your text is kept.",
  changed: "Changed on disk. Your text is kept.",
} as const;

const SURE = {
  reload: "Drop your changes and load the version on disk?",
  overwrite:
    "Replace the version on disk with yours? Whatever changed it, maybe the agent, is lost.",
} as const;

export function FileEditorConflict(props: {
  kind: keyof typeof COPY;
  disk: SaveBase | null;
  mine: string;
  busy: boolean;
  onReload(): void;
  onOverwrite(): void;
}): ReactElement {
  const [ask, setAsk] = useState<Ask>(null);
  const [comparing, setComparing] = useState(false);

  function confirm(): void {
    if (ask === "reload") {
      props.onReload();
    } else if (ask === "overwrite") {
      props.onOverwrite();
    }

    setAsk(null);
  }

  return (
    <div className="fe-notice" role="alert">
      <p>{COPY[props.kind]}</p>
      {ask === null ? (
        <div className="fe-notice-actions">
          <button
            type="button"
            className="button"
            aria-pressed={comparing}
            disabled={props.disk === null}
            onClick={() => setComparing(!comparing)}
          >
            Compare
          </button>
          <button
            type="button"
            className="button"
            disabled={props.busy}
            onClick={() => setAsk("reload")}
          >
            Reload
          </button>
          {props.kind === "conflict" && (
            <button
              type="button"
              className="button"
              disabled={props.busy}
              onClick={() => setAsk("overwrite")}
            >
              Overwrite
            </button>
          )}
        </div>
      ) : (
        <div className="fe-notice-actions">
          <span>{SURE[ask]}</span>
          <button type="button" className="button primary" onClick={confirm}>
            {ask === "reload" ? "Reload" : "Overwrite"}
          </button>
          <button type="button" className="button" onClick={() => setAsk(null)}>
            Cancel
          </button>
        </div>
      )}
      {comparing && props.disk && <FileEditorCompare disk={props.disk.text} mine={props.mine} />}
    </div>
  );
}
