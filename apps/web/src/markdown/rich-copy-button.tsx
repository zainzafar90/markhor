import type { ReactElement } from "react";

import { CheckIcon, CopyIcon } from "./code-icons.tsx";
import { copyCode, copyLabel, type CopyEnvironment, type CopyResult } from "./markdown-copy.ts";
import { FLASH_MS, useFlash } from "./use-flash.ts";

/* hints that need reading stay longer */
const HINT_MS = 4_000;

/* no code element to select: copy is write-only here */
function environment(): CopyEnvironment {
  const clipboard: Clipboard | undefined = navigator.clipboard;

  return {
    secure: window.isSecureContext,
    writeText: clipboard ? (text) => clipboard.writeText(text) : null,
    selectText: () => false,
  };
}

/* getText runs on click, so rendering never builds the text */
export function RichCopyButton(props: { label: string; getText(): string }): ReactElement {
  const [result, flash] = useFlash<CopyResult>();

  async function onCopy(): Promise<void> {
    const outcome = await copyCode(props.getText(), environment());

    flash(outcome, outcome.kind === "copied" ? FLASH_MS : HINT_MS);
  }

  return (
    <button type="button" className="md-code-action" onClick={() => void onCopy()}>
      {result?.kind === "copied" ? <CheckIcon /> : <CopyIcon />}
      <span aria-live="polite">{result === null ? props.label : copyLabel(result)}</span>
    </button>
  );
}
