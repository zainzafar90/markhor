import { use, type ReactElement } from "react";

import type { FileRef } from "../../file-links/file-link-scan.ts";
import { FileLinksContext } from "../../file-links/file-links-context.ts";

import { CheckIcon, CopyIcon } from "../../markdown/code/code-icons.tsx";
import { copyLabel, type CopyResult } from "../../markdown/blocks/markdown-copy.ts";
import { FLASH_MS, useFlash } from "../../markdown/blocks/use-flash.ts";
import { copyText } from "../../ui/browser-copy.ts";

/* hints that need reading stay longer */
const HINT_MS = 4_000;

export function CopyPathButton(props: { path: string }): ReactElement {
  const [result, flash] = useFlash<CopyResult>();

  async function onCopy(): Promise<void> {
    const outcome = await copyText(props.path);

    flash(outcome, outcome.kind === "copied" ? FLASH_MS : HINT_MS);
  }

  const label = result === null ? "Copy path" : copyLabel(result);

  return (
    <button
      type="button"
      className="diff-file-action"
      aria-label={label}
      title={label}
      onClick={() => void onCopy()}
    >
      {result?.kind === "copied" ? <CheckIcon /> : <CopyIcon />}
    </button>
  );
}

export type Viewed = { on: boolean; onChange(on: boolean): void };

export function ViewedToggle(props: { viewed: Viewed; path: string }): ReactElement {
  return (
    <label className="diff-viewed">
      <input
        type="checkbox"
        checked={props.viewed.on}
        aria-label={`Viewed ${props.path}`}
        onChange={(event) => props.viewed.onChange(event.target.checked)}
      />
      <span className="diff-viewed-text">Viewed</span>
    </label>
  );
}

export function OpenInEditorButton(props: { fileRef: FileRef }): ReactElement | null {
  const links = use(FileLinksContext);

  if (links === null) {
    return null;
  }

  return (
    <button
      type="button"
      className="diff-file-action diff-file-editor"
      title="Open in editor"
      onClick={() => links.openEditor(props.fileRef)}
    >
      Editor
    </button>
  );
}
