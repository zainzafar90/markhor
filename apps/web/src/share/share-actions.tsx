import { useState, type ReactElement } from "react";

import { copyLabel } from "../markdown/blocks/markdown-copy.ts";
import { copyText } from "../ui/browser-copy.ts";
import type { ShareFile } from "./share-file.ts";
import { canShareFile, downloadShareFile, shareFileSheet, type SaveOutcome } from "./share-save.ts";

type Status =
  | { kind: "idle" }
  | { kind: "working" }
  | { kind: "done"; text: string }
  | { kind: "failed"; message: string };

type Action = "copy" | "download" | "share";

function outcomeStatus(outcome: SaveOutcome, done: string): Status {
  if (outcome.kind === "failed") {
    return { kind: "failed", message: outcome.message };
  }

  return outcome.kind === "saved" ? { kind: "done", text: done } : { kind: "idle" };
}

async function perform(action: Action, file: ShareFile): Promise<Status> {
  if (action === "download") {
    return outcomeStatus(downloadShareFile(file), `Saved ${file.name}`);
  }

  if (action === "share") {
    return canShareFile(file)
      ? outcomeStatus(await shareFileSheet(file), "Shared")
      : { kind: "failed", message: "This device cannot share a file here. Use Download." };
  }

  const copied = await copyText(file.text);

  return copied.kind === "failed"
    ? { kind: "failed", message: copied.message }
    : { kind: "done", text: copyLabel(copied) };
}

/* shares the reviewed file, never a rebuilt one */
export function ShareActions(props: { file: ShareFile | null }): ReactElement {
  const [status, setStatus] = useState<Status>({ kind: "idle" });
  const working = status.kind === "working";
  const canSheet = typeof navigator.share === "function";

  async function run(action: Action): Promise<void> {
    if (props.file === null) {
      return;
    }

    setStatus({ kind: "working" });
    setStatus(await perform(action, props.file));
  }

  const disabled = working || props.file === null;

  return (
    <div className="modal-actions share-actions">
      <span className="share-status" role="status">
        {status.kind === "working" && "Working…"}
        {status.kind === "done" && status.text}
      </span>
      {status.kind === "failed" && (
        <span className="form-error" role="alert">
          {status.message}
        </span>
      )}
      <button type="button" className="button" disabled={disabled} onClick={() => void run("copy")}>
        Copy
      </button>
      {canSheet && (
        <button
          type="button"
          className="button"
          disabled={disabled}
          onClick={() => void run("share")}
        >
          Share…
        </button>
      )}
      <button
        type="button"
        className="button primary"
        disabled={disabled}
        onClick={() => void run("download")}
      >
        Download
      </button>
    </div>
  );
}
