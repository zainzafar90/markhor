import { parseJsonText, type Parsed } from "../contract/contract-reader.ts";
import { readErrorReply } from "../contract/reply-contract.ts";
import { withoutSecrets } from "../errors/error-secrets.ts";
import type { ApiResult } from "./zenro-api.ts";

const REQUEST_TIMEOUT_MS = 15_000;

export type HttpApiOptions = {
  baseUrl: string;
  token: () => string | null;
  fetch?: typeof fetch;
};

export type Decode<T> = (text: string) => Parsed<T>;

export type HttpCall = <T>(
  method: "GET" | "POST",
  path: string,
  decode: Decode<T>,
  body?: unknown,
  timeoutMs?: number,
  signal?: AbortSignal,
) => Promise<ApiResult<T>>;

export function json<T>(read: (value: unknown) => T): Decode<T> {
  return (text) => parseJsonText(read, text);
}

function retryAfterMs(response: Response): number | null {
  const seconds = Number(response.headers.get("Retry-After"));

  return Number.isFinite(seconds) && seconds >= 0 ? seconds * 1_000 : null;
}

async function toResult<T>(response: Response, decode: Decode<T>): Promise<ApiResult<T>> {
  const text = await response.text();

  if (response.ok) {
    const parsed = decode(text);

    return parsed.ok
      ? { kind: "ok", status: response.status, value: parsed.value }
      : { kind: "unknown", reason: `HTTP ${response.status} with invalid body (${parsed.error})` };
  }

  const error = parseJsonText(readErrorReply, text);

  if (!error.ok) {
    return { kind: "unknown", reason: `HTTP ${response.status} without a contract error body` };
  }

  return {
    kind: "rejected",
    status: response.status,
    error: { ...error.value, message: withoutSecrets(error.value.message) },
    retryAfterMs: retryAfterMs(response),
  };
}

function networkReason(error: unknown): string {
  if (error instanceof DOMException && error.name === "TimeoutError") {
    return "request timed out";
  }

  return error instanceof Error
    ? `network error: ${withoutSecrets(error.message)}`
    : "network error";
}

export function createHttpCall(options: HttpApiOptions, fetcher: typeof fetch): HttpCall {
  function headers(hasBody: boolean): Headers {
    const result = new Headers({ Accept: "application/json" });
    const token = options.token();

    if (token) {
      result.set("Authorization", `Bearer ${token}`);
    }

    if (hasBody) {
      result.set("Content-Type", "application/json");
    }

    return result;
  }

  return async (method, path, decode, body, timeoutMs = REQUEST_TIMEOUT_MS, signal) => {
    let response: Response;

    try {
      response = await fetcher(`${options.baseUrl}${path}`, {
        method,
        headers: headers(body !== undefined),
        body: body === undefined ? undefined : JSON.stringify(body),
        signal: AbortSignal.any([AbortSignal.timeout(timeoutMs), ...(signal ? [signal] : [])]),
      });
    } catch (error) {
      return { kind: "unknown", reason: networkReason(error) };
    }

    try {
      return await toResult(response, decode);
    } catch (error) {
      return { kind: "unknown", reason: networkReason(error) };
    }
  };
}
