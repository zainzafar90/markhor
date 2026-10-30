import { parseJsonText, type Parsed } from "../contract/contract-reader.ts";
import { readErrorReply } from "../contract/reply-contract.ts";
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

async function toResult<T>(response: Response, decode: Decode<T>): Promise<ApiResult<T>> {
  const text = await response.text();

  if (response.ok) {
    const parsed = decode(text);

    return parsed.ok
      ? { kind: "ok", status: response.status, value: parsed.value }
      : { kind: "unknown", reason: `HTTP ${response.status} with invalid body (${parsed.error})` };
  }

  return toRejection(response, text);
}

function toRejection(response: Response, text: string): ApiResult<never> {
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
    Accept: "application/json; markhor-worktrees=1; zenro-worktrees=1; markhor-summary=1; zenro-summary=1",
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
      return { kind: "unknown", reason: networkReason(error) };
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
      return { kind: "unknown", reason: networkReason(error) };
    }

    try {
      return await toResult(response, decode);
    } catch (error) {
      return { kind: "unknown", reason: networkReason(error) };
    }
  };
}
