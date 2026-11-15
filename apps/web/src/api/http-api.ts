import { readApprovalReply } from "../contract/run/approval-contract.ts";
import { readBlockPage } from "../contract/run/block-contract.ts";
import { readChatSettingsReply } from "../contract/conversation/chat-settings-contract.ts";
import { readModelsReply } from "../contract/agent/model-list-contract.ts";
import { readMarksReply } from "../contract/conversation/conversation-marks-contract.ts";
import { readConversationList } from "../contract/conversation/conversation-contract.ts";
import { readConversationCreatedReply } from "../contract/conversation/conversation-created-contract.ts";
import { readConversationRenamedReply } from "../contract/conversation/conversation-rename-contract.ts";
import {
  readAcceptedReply,
  readOkReply,
  readSendAgainReply,
} from "../contract/conversation/reply-contract.ts";
import { readEnvironmentInfo } from "../contract/workspace/environment-info-contract.ts";
import { readQuestionReply } from "../contract/run/question-contract.ts";
import { readSearchResults } from "../contract/conversation/search-contract.ts";
import { withDeviceProof } from "../auth/proof/proof-fetch.ts";
import { createLazyClients } from "./http-api-lazy.ts";
import { openEventStream } from "./event-stream.ts";
import {
  chatPath,
  createBlobCall,
  createHttpCall,
  json,
  type Decode,
  type HttpApiOptions,
} from "./http-call.ts";
import { createHttpAttachmentApi } from "../attachments/attachment-api.ts";
import { createHttpAgentCommandsApi } from "../composer/slash/agent-commands-api.ts";
import { createHttpStashApi } from "../composer/stash/stash-api.ts";
import { createHttpChatGroupApi } from "../chat-group/chat-group-api.ts";
import { createHttpFilesApi } from "../files/files-api.ts";
import { createHttpProjectIconApi } from "../projects/icon/project-icon-api.ts";
import { createHttpPublishedThemeApi } from "../theme/published/published-theme-api.ts";
import { createHttpMediaApi } from "../media/media-api.ts";
import { createHttpPagesApi } from "../agent-pages/link/page-api.ts";
import { createHttpFindApi } from "../find/find-api.ts";
import { createHttpProjectSearchApi } from "../project-search/project-search-api.ts";
import { createHttpBookmarkApi } from "../timeline/bookmark-api.ts";
import { createHttpFavouritesApi } from "../models/favourites-api.ts";
import { createHttpPreviewApi } from "../preview/preview-api.ts";
import { createHttpQueueApi } from "../queue/queue-api.ts";
import { createHttpRewindApi } from "../rewind/rewind-api.ts";
import { createLazyTerminalApi } from "../terminal/terminal-api-lazy.ts";
import { createHttpTailnetApi } from "../tailnet/tailnet-api.ts";
import { createHttpUpdateApi } from "../update/update-api.ts";
import { createHttpUsageApi } from "../usage/usage-api.ts";
import { createHttpBackgroundTasksApi } from "../background/background-tasks-api.ts";
import { createHttpIdleCompactionApi } from "../cache-notice/idle-compaction-api.ts";
import { createHttpShelfApi } from "../sidebar/shelve/shelf-api.ts";
import { createHttpWarmApi } from "../warm/warm-api.ts";
import { createHttpSubagentStopApi } from "../transcript/subagent/subagent-stop-api.ts";
import { createHttpWorkspaceApi } from "./http-workspace-api.ts";
import { PAGE_LIMIT, type MarkhorApi } from "./markhor-api.ts";

/* server may start an ACP agent to ask */
const ACP_MODELS_MS = 20_000;

/* blobs are opaque text, not contract JSON */
const plainText: Decode<string> = (text) => ({ ok: true, value: text });

export function createHttpApi(options: HttpApiOptions): MarkhorApi {
  const fetcher = options.fetch ?? withDeviceProof(globalThis.fetch.bind(globalThis));
  const call = createHttpCall(options, fetcher);
  const blobCall = createBlobCall(options, fetcher);
  const id = encodeURIComponent;

  return {
    ...createHttpWorkspaceApi(call),
    ...createHttpUsageApi(call),
    ...createHttpUpdateApi(call),
    ...createHttpTailnetApi(call),
    ...createLazyClients(call),
    ...createHttpChatGroupApi(call),
    ...createHttpWarmApi(call),
    ...createHttpBackgroundTasksApi(call),
    ...createHttpIdleCompactionApi(call),
    ...createHttpShelfApi(call),
    ...createHttpSubagentStopApi(call),
    ...createHttpQueueApi(call),
    ...createLazyTerminalApi(call, {
      baseUrl: options.baseUrl,
      token: options.token,
      fetch: fetcher,
    }),
    ...createHttpPreviewApi(call),
    ...createHttpFilesApi(call),
    ...createHttpProjectIconApi(call),
    ...createHttpPublishedThemeApi(call),
    ...createHttpMediaApi(blobCall, call, options.baseUrl),
    ...createHttpPagesApi(call, options.baseUrl),
    ...createHttpFindApi(call),
    ...createHttpProjectSearchApi(call),
    ...createHttpBookmarkApi(call),
    ...createHttpRewindApi(call),
    ...createHttpFavouritesApi(call),
    ...createHttpStashApi(call),
    ...createHttpAgentCommandsApi(call),
    ...createHttpAttachmentApi(call, blobCall),
    getEnvironment: (signal) =>
      call("GET", "/v1/environment", json(readEnvironmentInfo), undefined, undefined, signal),
    listConversations: () => call("GET", "/v1/conversations", json(readConversationList)),
    createConversation: (body) =>
      call("POST", "/v1/conversations", json(readConversationCreatedReply), body),
    renameConversation: (conversationId, body) =>
      call("POST", chatPath(conversationId, "title"), json(readConversationRenamedReply), body),
    changeSettings: (conversationId, body) =>
      call("POST", chatPath(conversationId, "settings"), json(readChatSettingsReply), body),
    changeAgentOptions: (conversationId, body) =>
      call("POST", chatPath(conversationId, "agent-options"), json(readChatSettingsReply), body),
    markConversation: (conversationId, change) =>
      call("POST", chatPath(conversationId, "marks"), json(readMarksReply), change),
    listModels: (harness, acpAgent, project) => {
      const query = new URLSearchParams({
        harness,
        ...(acpAgent ? { acp_agent: acpAgent } : {}),
        ...(project ? { project } : {}),
      });

      return call("GET", `/v1/models?${query}`, json(readModelsReply), undefined, ACP_MODELS_MS);
    },
    submitCommand: (conversationId, body) =>
      call("POST", chatPath(conversationId, "commands"), json(readAcceptedReply), body),
    resumeQueue: (conversationId) =>
      call("POST", chatPath(conversationId, "queue/resume"), json(readOkReply), {}),
    resolveCommand: (commandId, body) =>
      call("POST", `/v1/commands/${id(commandId)}/resolve`, json(readOkReply), body),
    sendAgain: (commandId) =>
      call("POST", `/v1/commands/${id(commandId)}/send-again`, json(readSendAgainReply), {}),
    decideApproval: (approvalId, body) =>
      call("POST", `/v1/approvals/${id(approvalId)}/decision`, json(readApprovalReply), body),
    answerQuestion: (questionId, body) =>
      call("POST", `/v1/questions/${id(questionId)}/answer`, json(readQuestionReply), body),
    getBlocks: (conversationId, before, signal) => {
      const query = new URLSearchParams({ limit: String(PAGE_LIMIT) });

      if (before !== null) {
        query.set("before", String(before));
      }

      return call(
        "GET",
        chatPath(conversationId, `blocks?${query}`),
        json(readBlockPage),
        undefined,
        undefined,
        signal,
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
