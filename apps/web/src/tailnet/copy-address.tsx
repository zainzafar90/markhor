import { useState, type ReactElement } from "react";

import { CheckIcon, CopyIcon } from "../ui/icons.tsx";
import { IconButton } from "../ui/icon-button.tsx";

export function CopyAddress(props: { address: string }): ReactElement {
  const [copied, setCopied] = useState(false);

  async function copy(): Promise<void> {
    try {
      await navigator.clipboard.writeText(props.address);
      setCopied(true);
    } catch {
      setCopied(false);
    }
  }

  return (
    <IconButton label={copied ? "Copied" : "Copy HTTPS address"} onClick={() => void copy()}>
      {copied ? <CheckIcon /> : <CopyIcon />}
    </IconButton>
  );
}
