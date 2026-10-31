import type { ReactElement } from "react";

import { CheckIcon, CopyIcon } from "../../markdown/code/code-icons.tsx";
import { copyCode, copyLabel, type CopyResult } from "../../markdown/blocks/markdown-copy.ts";
import { useFlash } from "../../markdown/blocks/use-flash.ts";
import { browserCopyEnvironment } from "../../ui/browser-copy.ts";

/* the raw text, exactly as sent */
export function MessageCopyButton(props: { text: string }): ReactElement {
  const [copied, flash] = useFlash<CopyResult>();

  async function copy(): Promise<void> {
    flash(await copyCode(props.text, browserCopyEnvironment()));
  }

  return (
    <button
      type="button"
      className="message-row-button"
      aria-label="Copy message"
      title="Copy message"
      onClick={() => void copy()}
    >
      {copied?.kind === "copied" ? <CheckIcon /> : <CopyIcon />}
      <span className="message-row-note" aria-live="polite">
        {copied ? copyLabel(copied) : ""}
      </span>
    </button>
  );
}
