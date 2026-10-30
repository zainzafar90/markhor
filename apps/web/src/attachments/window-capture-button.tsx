import type { ReactElement } from "react";

import { CaptureIcon } from "../art/icon.tsx";
import { useWindowCapture } from "./use-window-capture.ts";

export function WindowCaptureButton(props: {
  onFiles(files: File[]): void;
  onNotice(message: string): void;
}): ReactElement | null {
  const { supported, busy, capture } = useWindowCapture(props.onFiles, props.onNotice);

  if (!supported) {
    return null;
  }

  return (
    <button
      type="button"
      className="control-trigger composer-attach"
      data-testid="capture-window"
      aria-label="Capture a window as a screenshot"
      title="Capture a window as a screenshot (you review it before sending)"
      aria-busy={busy || undefined}
      disabled={busy}
      onClick={capture}
    >
      <CaptureIcon size={14} />
    </button>
  );
}
