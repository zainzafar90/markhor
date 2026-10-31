import { MAX_IMAGE_BYTES } from "../contract/workspace/attachment-contract.ts";

export type CaptureEncoding = "image/png" | "image/jpeg";

/* JPEG only when PNG breaks the image limit */
export function captureEncoding(pngBytes: number): CaptureEncoding {
  return pngBytes > MAX_IMAGE_BYTES ? "image/jpeg" : "image/png";
}

export function screenshotName(now: number, encoding: CaptureEncoding): string {
  return `screenshot-${now}.${encoding === "image/png" ? "png" : "jpg"}`;
}

/* the picker closed or permission denied */
export function isCaptureCancel(error: unknown): boolean {
  return (
    error instanceof DOMException &&
    (error.name === "NotAllowedError" || error.name === "AbortError")
  );
}

export type CaptureHost = {
  hasDisplayMedia: boolean;
  /* phones and tablets: no window to capture */
  coarsePointer: boolean;
  userAgent: string;
};

export function canCaptureWindow(host: CaptureHost): boolean {
  const ios = /iPhone|iPad|iPod/.test(host.userAgent);

  return host.hasDisplayMedia && !host.coarsePointer && !ios;
}
