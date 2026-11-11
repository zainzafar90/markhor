import { useEffect, useRef, useState, type ReactElement } from "react";

import { CheckIcon, CopyIcon } from "../ui/icons.tsx";
import { copyText } from "../ui/browser-copy.ts";
import { Tooltip } from "../ui/tooltip.tsx";

const FLASH_MS = 1500;

/* copied flashes after a user click only */
function useCopy(text: string): { copied: boolean; copy(): void } {
  const [copied, setCopied] = useState(false);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);

  useEffect(
    () => () => {
      if (timer.current !== null) {
        clearTimeout(timer.current);
      }
    },
    [],
  );

  function copy(): void {
    void copyText(text).then((result) => {
      setCopied(result.kind === "copied");
      timer.current = setTimeout(() => setCopied(false), FLASH_MS);
    });
  }

  return { copied, copy };
}

export function CopyIconButton(props: { text: string; label: string }): ReactElement {
  const { copied, copy } = useCopy(props.text);

  return (
    <Tooltip label={copied ? "Copied" : props.label}>
      <button type="button" className="agent-copy" aria-label={props.label} onClick={copy}>
        {copied ? <CheckIcon /> : <CopyIcon />}
      </button>
    </Tooltip>
  );
}

export function CopyCommandButton(props: { text: string; label: string }): ReactElement {
  const { copied, copy } = useCopy(props.text);

  return (
    <button type="button" className="button agent-button" onClick={copy}>
      {copied ? <CheckIcon /> : <CopyIcon />}
      {copied ? "Copied" : props.label}
    </button>
  );
}
