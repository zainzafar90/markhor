import { shellPart } from "../../shell/shell-bridge.ts";

type NativeShell = { window(): Promise<unknown> };

export function nativeCaptureAvailable(): boolean {
  return shellPart<NativeShell>("screenCapture", ["window"]) !== null;
}

/* empty bytes: the user cancelled */
export function fileFromNativeCapture(bytes: unknown, now: number): File | null {
  if (!(bytes instanceof ArrayBuffer)) {
    throw new Error("the app returned no screenshot data");
  }

  if (bytes.byteLength === 0) {
    return null;
  }

  return new File([bytes], `screenshot-${now}.png`, { type: "image/png" });
}

/* null when cancelled; rejections carry plain words */
export async function captureNativeWindow(now: number): Promise<File | null> {
  const shell = shellPart<NativeShell>("screenCapture", ["window"]);

  if (shell === null) {
    throw new Error("screenshots are not available here");
  }

  try {
    return fileFromNativeCapture(await shell.window(), now);
  } catch (error) {
    const message = typeof error === "string" ? error : "the screenshot failed";

    throw new Error(message, { cause: error });
  }
}
