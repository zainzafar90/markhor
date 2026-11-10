export class OpenVsxError extends Error {
  override readonly name = "OpenVsxError";
}

export function isAbort(error: unknown): boolean {
  return error instanceof DOMException && error.name === "AbortError";
}

export function messageOf(error: unknown): string {
  return error instanceof OpenVsxError ? error.message : "Something went wrong. Try again.";
}
