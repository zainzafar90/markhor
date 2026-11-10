import { useEffect, useRef, useState } from "react";

import { captureWindow, windowCaptureSupported } from "./window-capture.ts";
import { onWindowCaptureRequest } from "./capture/window-capture-request.ts";
import { isCaptureCancel } from "./window-capture-rules.ts";

export type WindowCapture = { supported: boolean; busy: boolean; capture(): void };

/* B8/B9: captured here, staged, never sent alone */
export function useWindowCapture(
  onFiles: (files: File[]) => void,
  onNotice: (message: string) => void,
): WindowCapture {
  const [supported] = useState(windowCaptureSupported);
  const [busy, setBusy] = useState(false);

  async function run(): Promise<void> {
    if (busy) {
      return;
    }

    setBusy(true);

    try {
      onFiles([await captureWindow(Date.now())]);
    } catch (error) {
      if (!isCaptureCancel(error)) {
        console.warn("markhor: window capture failed", error);
        onNotice(`Screenshot not taken: ${error instanceof Error ? error.message : String(error)}`);
      }
    } finally {
      setBusy(false);
    }
  }

  const latest = useRef(run);

  useEffect(() => {
    latest.current = run;
  });
  useEffect(() => onWindowCaptureRequest(() => void latest.current()), []);

  return { supported, busy, capture: () => void run() };
}
