import type { ReactElement } from "react";

import { copyLabel, type CopyResult } from "../markdown/blocks/markdown-copy.ts";
import { FLASH_MS, useFlash } from "../markdown/blocks/use-flash.ts";
import { copyText } from "../ui/browser-copy.ts";

/* virtual rows hide text from select-all */
export function CopyFileButton(props: { text: string }): ReactElement {
  const [copied, flashCopied] = useFlash<CopyResult>();

  return (
    <button
      type="button"
      className="button small"
      onClick={() => void copyText(props.text).then((result) => flashCopied(result, FLASH_MS))}
    >
      <span aria-live="polite">{copied ? copyLabel(copied) : "Copy file"}</span>
    </button>
  );
}
