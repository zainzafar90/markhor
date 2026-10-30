import { isObject, type Json } from "./spec-read.ts";

export type MarkhorServer = { origin: string; token: string };

const REQUEST_TIMEOUT_MS = 30_000;
const RETRY_DELAYS_MS = [500, 2_000, 8_000];
const TRANSIENT_STATUS = new Set([429, 503]);

/* an error reply from the server, with its code */
export class MarkhorApiError extends Error {
  readonly status: number;
  readonly code: string | null;

  constructor(status: number, code: string | null, message: string) {
    super(message);
    this.status = status;
    this.code = code;
  }
}

function sleep(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

function errorCode(body: unknown): string | null {
  return isObject(body) && typeof body["error"] === "string" ? body["error"] : null;
}

function parseBody(text: string): unknown {
  if (text === "") {
    return {};
  }

  try {
    return JSON.parse(text);
  } catch {
    return { message: text.slice(0, 300) };
  }
}

async function once(server: MarkhorServer, method: string, path: string, body?: unknown) {
  const response = await fetch(`${server.origin}${path}`, {
    method,
    headers: { Authorization: `Bearer ${server.token}`, "Content-Type": "application/json" },
    body: body === undefined ? undefined : JSON.stringify(body),
    signal: AbortSignal.timeout(REQUEST_TIMEOUT_MS),
  });
  const parsed = parseBody(await response.text());

  if (!response.ok) {
    const code = errorCode(parsed);
    const message = isObject(parsed) ? String(parsed["message"] ?? "") : "";

    throw new MarkhorApiError(
      response.status,
      code,
      `${method} ${path}: HTTP ${response.status} ${code ?? ""} ${message}`.trim(),
    );
  }

  if (!isObject(parsed)) {
    throw new MarkhorApiError(response.status, null, `${method} ${path}: reply is not an object`);
  }

  return parsed;
}

function isTransient(error: unknown): boolean {
  if (error instanceof MarkhorApiError) {
    return TRANSIENT_STATUS.has(error.status);
  }

  return (
    error instanceof TypeError || (error instanceof DOMException && error.name === "TimeoutError")
  );
}

/* every caller sends idempotent, id-keyed requests */
export async function markhorCall(
  server: MarkhorServer,
  method: "GET" | "POST",
  path: string,
  body?: unknown,
): Promise<Json> {
  for (let attempt = 0; ; attempt += 1) {
    try {
      return await once(server, method, path, body);
    } catch (error) {
      const delay = RETRY_DELAYS_MS[attempt];

      if (!isTransient(error) || delay === undefined) {
        throw error;
      }

      console.warn(
        `agent-bench: ${method} ${path} failed, retrying in ${delay} ms:`,
        String(error),
      );
      await sleep(delay);
    }
  }
}

export function replyString(reply: Json, key: string, what: string): string {
  const value = reply[key];

  if (typeof value !== "string") {
    throw new Error(`${what}: reply has no ${key}: ${JSON.stringify(reply).slice(0, 300)}`);
  }

  return value;
}

export async function journalHead(server: MarkhorServer): Promise<number> {
  const reply = await markhorCall(server, "GET", "/v1/environment");
  const seq = reply["seq"];

  if (typeof seq !== "number") {
    throw new Error(`/v1/environment has no numeric seq: ${JSON.stringify(reply)}`);
  }

  return seq;
}

export async function harnesses(server: MarkhorServer): Promise<string[]> {
  const reply = await markhorCall(server, "GET", "/v1/environment");
  const list = reply["harnesses"];

  return Array.isArray(list) ? list.map(String) : [];
}
