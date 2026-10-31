import { useState, type ReactElement } from "react";

import type { ShareFormat } from "../contract/transfer/share-contract.ts";
import { copyLabel } from "../markdown/blocks/markdown-copy.ts";
import { copyText } from "../ui/browser-copy.ts";
import { buildShareFile, type ShareFile } from "./share-file.ts";
import type { ShareTheme } from "./share-html-style.ts";
import { canShareFile, downloadShareFile, shareFileSheet, type SaveOutcome } from "./share-save.ts";
import { loadHtmlRenderer } from "./use-html-renderer.ts";
import type { FullExport } from "./use-share-export.ts";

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

/* fetches the whole export, never the cut preview */
export function ShareActions(props: {
  format: ShareFormat;
  theme: ShareTheme | null;
  ready: boolean;
  fetchFull(): Promise<FullExport>;
}): ReactElement {
  const [status, setStatus] = useState<Status>({ kind: "idle" });
  const working = status.kind === "working";
  const canSheet = typeof navigator.share === "function";

  async function run(action: Action): Promise<void> {
    setStatus({ kind: "working" });

    const full = await props.fetchFull();

    if (full.kind === "failed") {
      setStatus({ kind: "failed", message: full.message });
      return;
    }

    let html = null;

    try {
      if (props.format === "html" && full.result.body.kind === "items") {
        html = await loadHtmlRenderer(full.result.body.items);
      }
    } catch (error) {
      console.warn("markhor: the share renderer failed to load", error);
      setStatus({ kind: "failed", message: "Couldn't prepare the HTML file. Try again." });
      return;
    }

    const built = buildShareFile(full.result, props.format, props.theme, html);

    setStatus(
      built.kind === "ok"
        ? await perform(action, built.file)
        : { kind: "failed", message: built.reason },
    );
  }

  const disabled = working || !props.ready;

  return (
    <div className="modal-actions share-actions">
      <span className="share-status" role="status">
        {status.kind === "working" && "Preparing the file…"}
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
