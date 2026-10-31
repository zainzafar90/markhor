import { parseJsonText, type Parsed } from "../contract/contract-reader.ts";
import { readErrorReply } from "../contract/conversation/reply-contract.ts";
import { withoutSecrets } from "../errors/error-secrets.ts";
import type { ApiResult } from "./markhor-api.ts";

const REQUEST_TIMEOUT_MS = 15_000;

export type HttpApiOptions = {
  baseUrl: string;
  token: () => string | null;
  fetch?: typeof fetch;
};

export type Decode<T> = (text: string) => Parsed<T>;

export type HttpCall = <T>(
  method: "GET" | "POST" | "PUT" | "PATCH" | "DELETE",
  path: string,
  decode: Decode<T>,
  body?: unknown,
  timeoutMs?: number,
  signal?: AbortSignal,
) => Promise<ApiResult<T>>;

/* binary GET: attachment bytes */
export type BlobCall = (path: string) => Promise<ApiResult<Blob>>;

export function json<T>(read: (value: unknown) => T): Decode<T> {
  return (text) => parseJsonText(read, text);
}

/* one chat's route; the id is escaped here */
export function chatPath(conversationId: string, tail: string): string {
  return `/v1/conversations/${encodeURIComponent(conversationId)}/${tail}`;
}

/* one project's route; the id is escaped here */
export function projectPath(projectId: string, tail: string): string {
  return `/v1/projects/${encodeURIComponent(projectId)}/${tail}`;
}

/* "?a=b" for the set entries, "" when none are */
export function queryString(entries: Record<string, string | null>): string {
  const params = new URLSearchParams();

  for (const [name, value] of Object.entries(entries)) {
    if (value !== null) {
      params.set(name, value);
    }
  }

  const text = params.toString();

  return text === "" ? "" : `?${text}`;
}

function retryAfterMs(response: Response): number | null {
  const seconds = Number(response.headers.get("Retry-After"));

  return Number.isFinite(seconds) && seconds >= 0 ? seconds * 1_000 : null;
}

/* the screen shows plain words; this detail goes to the console */
function unknownReply(reason: string, unreadable: boolean): ApiResult<never> {
  const safe = withoutSecrets(reason);

  console.warn("markhor: no usable reply", safe);

  return unreadable
    ? { kind: "unknown", reason: safe, unreadable: true }
    : { kind: "unknown", reason: safe };
}

async function toResult<T>(response: Response, decode: Decode<T>): Promise<ApiResult<T>> {
  const text = await response.text();

  if (response.ok) {
    const parsed = decode(text);

    return parsed.ok
      ? { kind: "ok", status: response.status, value: parsed.value }
      : unknownReply(`HTTP ${response.status} with invalid body (${parsed.error})`, true);
  }

  return toRejection(response, text);
}

function toRejection(response: Response, text: string): ApiResult<never> {
  const error = parseJsonText(readErrorReply, text);

  if (!error.ok) {
    return unknownReply(`HTTP ${response.status} without a contract error body`, true);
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

  return error instanceof Error ? `network error: ${error.message}` : "network error";
}

/* a Blob goes raw: attachment chunks */
function requestBody(body: unknown): BodyInit | undefined {
  if (body === undefined || body instanceof Blob) {
    return body;
  }

  return JSON.stringify(body);
}

function contentType(body: unknown): boolean | string {
  return body instanceof Blob ? "application/octet-stream" : body !== undefined;
}

function authHeaders(options: HttpApiOptions, body: boolean | string): Headers {
  const result = new Headers({
    Accept: "application/json; markhor-worktrees=1; markhor-summary=1",
  });
  const token = options.token();

  if (token) {
    result.set("Authorization", `Bearer ${token}`);
  }

  if (body !== false) {
    result.set("Content-Type", body === true ? "application/json" : body);
  }

  return result;
}

export function createBlobCall(options: HttpApiOptions, fetcher: typeof fetch): BlobCall {
  return async (path) => {
    try {
      const response = await fetcher(`${options.baseUrl}${path}`, {
        headers: authHeaders(options, false),
        signal: AbortSignal.timeout(REQUEST_TIMEOUT_MS),
      });

      if (!response.ok) {
        return toRejection(response, await response.text());
      }

      return { kind: "ok", status: response.status, value: await response.blob() };
    } catch (error) {
      return unknownReply(networkReason(error), false);
    }
  };
}

export function createHttpCall(options: HttpApiOptions, fetcher: typeof fetch): HttpCall {
  return async (method, path, decode, body, timeoutMs = REQUEST_TIMEOUT_MS, signal) => {
    let response: Response;

    try {
      response = await fetcher(`${options.baseUrl}${path}`, {
        method,
        headers: authHeaders(options, contentType(body)),
        body: requestBody(body),
        signal: AbortSignal.any([AbortSignal.timeout(timeoutMs), ...(signal ? [signal] : [])]),
      });
    } catch (error) {
      return unknownReply(networkReason(error), false);
    }

    try {
      return await toResult(response, decode);
    } catch (error) {
      return unknownReply(networkReason(error), false);
    }
  };
}
