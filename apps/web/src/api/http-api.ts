import { readApprovalReply } from "../contract/approval-contract.ts";
import { readBlockPage } from "../contract/block-contract.ts";
import { parseJsonText, type Parsed } from "../contract/contract-reader.ts";
import {
  readConversationCreatedReply,
  readConversationList,
  readConversationRenamedReply,
} from "../contract/conversation-contract.ts";
import {
  readAcceptedReply,
  readEnvironmentInfo,
  readErrorReply,
  readOkReply,
} from "../contract/reply-contract.ts";
import { readQuestionReply } from "../contract/question-contract.ts";
import { readSearchResults } from "../contract/search-contract.ts";
import { openEventStream } from "./event-stream.ts";
import { PAGE_LIMIT, type ApiResult, type ZenroApi } from "./zenro-api.ts";

const REQUEST_TIMEOUT_MS = 15_000;

export type HttpApiOptions = {
  baseUrl: string;
  token: () => string | null;
  fetch?: typeof fetch;
};

function retryAfterMs(response: Response): number | null {
  const seconds = Number(response.headers.get("Retry-After"));

  return Number.isFinite(seconds) && seconds >= 0 ? seconds * 1_000 : null;
}

type Decode<T> = (text: string) => Parsed<T>;

function json<T>(read: (value: unknown) => T): Decode<T> {
  return (text) => parseJsonText(read, text);
}

/* blobs are opaque text, not contract JSON */
const plainText: Decode<string> = (text) => ({ ok: true, value: text });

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
    error: error.value,
    retryAfterMs: retryAfterMs(response),
  };
}

function networkReason(error: unknown): string {
  if (error instanceof DOMException && error.name === "TimeoutError") {
    return "request timed out";
  }

  return error instanceof Error ? `network error: ${error.message}` : "network error";
}

export function createHttpApi(options: HttpApiOptions): ZenroApi {
  const fetcher = options.fetch ?? globalThis.fetch.bind(globalThis);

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

  async function call<T>(
    method: "GET" | "POST",
    path: string,
    decode: Decode<T>,
    body?: unknown,
  ): Promise<ApiResult<T>> {
    let response: Response;

    try {
      response = await fetcher(`${options.baseUrl}${path}`, {
        method,
        headers: headers(body !== undefined),
        body: body === undefined ? undefined : JSON.stringify(body),
        signal: AbortSignal.timeout(REQUEST_TIMEOUT_MS),
      });
    } catch (error) {
      return { kind: "unknown", reason: networkReason(error) };
    }

    try {
      return await toResult(response, decode);
    } catch (error) {
      return { kind: "unknown", reason: networkReason(error) };
    }
  }

  const id = encodeURIComponent;

  return {
    getEnvironment: () => call("GET", "/v1/environment", json(readEnvironmentInfo)),
    listConversations: () => call("GET", "/v1/conversations", json(readConversationList)),
    createConversation: (body) =>
      call("POST", "/v1/conversations", json(readConversationCreatedReply), body),
    renameConversation: (conversationId, body) =>
      call(
        "POST",
        `/v1/conversations/${id(conversationId)}/title`,
        json(readConversationRenamedReply),
        body,
      ),
    submitCommand: (conversationId, body) =>
      call(
        "POST",
        `/v1/conversations/${id(conversationId)}/commands`,
        json(readAcceptedReply),
        body,
      ),
    resumeQueue: (conversationId) =>
      call("POST", `/v1/conversations/${id(conversationId)}/queue/resume`, json(readOkReply), {}),
    resolveCommand: (commandId, body) =>
      call("POST", `/v1/commands/${id(commandId)}/resolve`, json(readOkReply), body),
    decideApproval: (approvalId, body) =>
      call("POST", `/v1/approvals/${id(approvalId)}/decision`, json(readApprovalReply), body),
    answerQuestion: (questionId, body) =>
      call("POST", `/v1/questions/${id(questionId)}/answer`, json(readQuestionReply), body),
    getBlocks: (conversationId, before) => {
      const query = new URLSearchParams({ limit: String(PAGE_LIMIT) });

      if (before !== null) {
        query.set("before", String(before));
      }

      return call(
        "GET",
        `/v1/conversations/${id(conversationId)}/blocks?${query}`,
        json(readBlockPage),
      );
    },
    getBlob: (blobId) => call("GET", `/v1/blobs/${id(blobId)}`, plainText),
    search: (q, conversationId, limit) => {
      const query = new URLSearchParams({ q });

      if (conversationId !== undefined) {
        query.set("conversation_id", conversationId);
      }

      if (limit !== undefined) {
        query.set("limit", String(limit));
      }

      return call("GET", `/v1/search?${query}`, json(readSearchResults));
    },
    streamEvents: (after, handlers) =>
      openEventStream({
        baseUrl: options.baseUrl,
        token: options.token,
        fetch: fetcher,
        after,
        handlers,
      }),
  };
}
