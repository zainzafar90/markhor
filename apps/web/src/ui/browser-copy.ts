import {
  copyCode,
  type CopyEnvironment,
  type CopyResult,
} from "../markdown/blocks/markdown-copy.ts";

/* the page's clipboard; select is the fallback when it is blocked */
export function browserCopyEnvironment(select: () => boolean = () => false): CopyEnvironment {
  const clipboard: Clipboard | undefined = navigator.clipboard;

  return {
    secure: window.isSecureContext,
    writeText: clipboard ? (text) => clipboard.writeText(text) : null,
    selectText: select,
  };
}

export function copyText(text: string): Promise<CopyResult> {
  return copyCode(text, browserCopyEnvironment());
}
