import { useEffect, useState, type ReactElement } from "react";

import { copyText } from "../ui/browser-copy.ts";

const SHOWN_MS = 1_500;

export function CopyButton(props: { text: string; label: string }): ReactElement {
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    if (!copied) {
      return;
    }

    const timer = setTimeout(() => setCopied(false), SHOWN_MS);

    return () => clearTimeout(timer);
  }, [copied]);

  return (
    <button
      type="button"
      className="copy-button"
      aria-label={props.label}
      onClick={() =>
        void copyText(props.text).then((result) => setCopied(result.kind === "copied"))
      }
    >
      {copied ? "Copied" : "Copy"}
    </button>
  );
}
