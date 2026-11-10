import { useId, useState, type ReactElement } from "react";

import type { AppSession } from "../../app/app-session.ts";
import { FolderBrowser } from "../folder-browser.tsx";

/* the server checks home, existence and folder-ness */
export function CloneParentField(props: {
  session: AppSession;
  value: string | null;
  onChange(path: string | null): void;
}): ReactElement {
  const buttonId = useId();
  const [open, setOpen] = useState(false);

  return (
    <div
      className="form-field"
      onKeyDown={(event) => {
        /* Enter must not submit the clone */
        if (event.key === "Enter" && event.target instanceof HTMLInputElement && open) {
          event.preventDefault();
        }
      }}
    >
      <label htmlFor={buttonId}>Parent folder (optional)</label>
      <p className="form-hint">
        {props.value ? <code>{props.value}</code> : "Default: your projects folder."}
      </p>
      <div className="clone-parent-actions">
        <button
          id={buttonId}
          type="button"
          className="button small"
          aria-expanded={open}
          onClick={() => setOpen(!open)}
        >
          {open ? "Hide folders" : "Choose folder"}
        </button>
        {props.value && (
          <button type="button" className="button small quiet" onClick={() => props.onChange(null)}>
            Use default
          </button>
        )}
      </div>
      {open && (
        <FolderBrowser
          session={props.session}
          chooseLabel="Use this folder"
          onChoose={(path) => {
            props.onChange(path);
            setOpen(false);
          }}
        />
      )}
    </div>
  );
}
