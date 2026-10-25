import { copyCode, type CopyResult } from "../markdown/markdown-copy.ts";

export function copyText(text: string): Promise<CopyResult> {
  const clipboard: Clipboard | undefined = navigator.clipboard;

  return copyCode(text, {
    secure: window.isSecureContext,
    writeText: clipboard ? (value) => clipboard.writeText(value) : null,
    selectText: () => false,
  });
}
