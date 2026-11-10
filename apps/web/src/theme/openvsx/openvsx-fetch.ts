import { OpenVsxError } from "./openvsx-error.ts";
import { OPENVSX_HOST } from "./openvsx-limits.ts";

export function isTrustedUrl(value: unknown): value is string {
  if (typeof value !== "string") {
    return false;
  }

  try {
    const url = new URL(value);

    return url.protocol === "https:" && url.hostname === OPENVSX_HOST && url.username === "";
  } catch {
    return false;
  }
}

function failure(error: unknown, caller: AbortSignal | undefined): Error {
  if (caller?.aborted) {
    return new DOMException("Cancelled", "AbortError");
  }

  if (error instanceof DOMException && error.name === "TimeoutError") {
    return new OpenVsxError("open-vsx.org took too long to answer. Try again.");
  }

  return new OpenVsxError("Could not reach open-vsx.org. Check your connection and try again.");
}

async function readCapped(response: Response, limit: number): Promise<Uint8Array> {
  const tooBig = new OpenVsxError("open-vsx.org sent more data than is safe to read.");
  const declared = Number(response.headers.get("content-length"));

  if (Number.isFinite(declared) && declared > limit) {
    throw tooBig;
  }

  const reader = response.body?.getReader();

  if (!reader) {
    throw new OpenVsxError("open-vsx.org sent an empty answer.");
  }

  const chunks: Uint8Array[] = [];
  let total = 0;

  for (;;) {
    const { done, value } = await reader.read();

    if (done) {
      break;
    }

    total += value.byteLength;

    if (total > limit) {
      await reader.cancel();
      throw tooBig;
    }

    chunks.push(value);
  }

  const out = new Uint8Array(total);
  let at = 0;

  for (const chunk of chunks) {
    out.set(chunk, at);
    at += chunk.byteLength;
  }

  return out;
}

export async function fetchCapped(
  url: string,
  limit: number,
  timeoutMs: number,
  signal?: AbortSignal,
): Promise<Uint8Array> {
  if (!isTrustedUrl(url)) {
    throw new OpenVsxError("That link is not on open-vsx.org.");
  }

  const timeout = AbortSignal.timeout(timeoutMs);
  const combined = signal ? AbortSignal.any([signal, timeout]) : timeout;

  try {
    const response = await fetch(url, { signal: combined, credentials: "omit" });

    if (!response.ok) {
      throw new OpenVsxError(`open-vsx.org answered with status ${response.status}.`);
    }

    return await readCapped(response, limit);
  } catch (error) {
    throw error instanceof OpenVsxError ? error : failure(error, signal);
  }
}
