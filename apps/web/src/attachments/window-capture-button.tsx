import { useState, type ReactElement } from "react";

import { CaptureIcon } from "../art/icon.tsx";
import { captureWindow, windowCaptureSupported } from "./window-capture.ts";
import { isCaptureCancel } from "./window-capture-rules.ts";

/* B8/B9: captured here, staged, never sent alone */
export function WindowCaptureButton(props: {
  onFiles(files: File[]): void;
  onNotice(message: string): void;
}): ReactElement | null {
  const [supported] = useState(windowCaptureSupported);
  const [busy, setBusy] = useState(false);

  if (!supported) {
    return null;
  }

  async function capture(): Promise<void> {
    setBusy(true);

    try {
      props.onFiles([await captureWindow(Date.now())]);
    } catch (error) {
      if (!isCaptureCancel(error)) {
        console.warn("markhor: window capture failed", error);
        props.onNotice(
          `Screenshot not taken: ${error instanceof Error ? error.message : String(error)}`,
        );
      }
    } finally {
      setBusy(false);
    }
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
      onClick={() => void capture()}
    >
      <CaptureIcon size={14} />
    </button>
  );
}
