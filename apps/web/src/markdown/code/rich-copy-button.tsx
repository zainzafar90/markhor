import type { ReactElement } from "react";

import { CheckIcon, CopyIcon } from "./code-icons.tsx";
import { copyText } from "../../ui/browser-copy.ts";
import { copyLabel, type CopyResult } from "../blocks/markdown-copy.ts";
import { FLASH_MS, useFlash } from "../blocks/use-flash.ts";

/* hints that need reading stay longer */
const HINT_MS = 4_000;

export function RichCopyButton(props: { label: string; getText(): string }): ReactElement {
  const [result, flash] = useFlash<CopyResult>();

  async function onCopy(): Promise<void> {
    const outcome = await copyText(props.getText());

    flash(outcome, outcome.kind === "copied" ? FLASH_MS : HINT_MS);
  }

  return (
    <button type="button" className="md-code-action" onClick={() => void onCopy()}>
      {result?.kind === "copied" ? <CheckIcon /> : <CopyIcon />}
      <span aria-live="polite">{result === null ? props.label : copyLabel(result)}</span>
    </button>
  );
}
