import { readApprovalReply } from "../contract/approval-contract.ts";
import { readBlockPage } from "../contract/block-contract.ts";
import { readChatSettingsReply } from "../contract/chat-settings-contract.ts";
import { readModelsReply } from "../contract/model-list-contract.ts";
import { readMarksReply } from "../contract/conversation-marks-contract.ts";
import { readConversationList } from "../contract/conversation-contract.ts";
import { readConversationCreatedReply } from "../contract/conversation-created-contract.ts";
import { readConversationRenamedReply } from "../contract/conversation-rename-contract.ts";
import { readAcceptedReply, readEnvironmentInfo, readOkReply } from "../contract/reply-contract.ts";
import { readQuestionReply } from "../contract/question-contract.ts";
import { readSearchResults } from "../contract/search-contract.ts";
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
import { createHttpChatGroupApi } from "../fan-out/fan-out-api.ts";
import { createHttpDevicesApi } from "../devices/devices-api.ts";
import { createHttpFileEditorApi } from "../file-editor/file-editor-api.ts";
import { createHttpFilesApi } from "../files/files-api.ts";
import { createHttpFindApi } from "../find/find-api.ts";
import { createHttpHandoffApi } from "../handoff/handoff-api.ts";
import { createHttpTransferApi } from "../transfer/transfer-api.ts";
import { createHttpProjectSearchApi } from "../project-search/project-search-api.ts";
import { createHttpBookmarkApi } from "../timeline/bookmark-api.ts";
import { createHttpImportApi } from "../import/import-api.ts";
import { createHttpFavouritesApi } from "../models/favourites-api.ts";
import { createHttpPreviewApi } from "../preview/preview-api.ts";
import { createHttpPrApi } from "../pull-requests/pr-api.ts";
import { createHttpPrWriteApi } from "../pull-requests/pr-write-api.ts";
import { createHttpQueueApi } from "../queue/queue-api.ts";
import { createHttpRewindApi } from "../rewind/rewind-api.ts";
import { createHttpAgentToolsApi } from "../agent-tools/agent-tools-api.ts";
import { createHttpAccountsApi } from "../accounts/accounts-api.ts";
import { createHttpAgentsApi } from "../agents/agents-api.ts";
import { createHttpScheduleApi } from "../schedule/schedule-api.ts";
import { createHttpScriptsApi } from "../scripts/scripts-api.ts";
import { createHttpShareApi } from "../share/share-api.ts";
import { createLazyTerminalApi } from "../terminal/terminal-api-lazy.ts";
import { createHttpUsageApi } from "../usage/usage-api.ts";
import { createHttpWarmApi } from "../warm/warm-api.ts";
import { createHttpWorktreeApi } from "../worktrees/worktree-api.ts";
import { createHttpWorkspaceApi } from "./http-workspace-api.ts";
import { PAGE_LIMIT, type ZenroApi } from "./zenro-api.ts";

/* blobs are opaque text, not contract JSON */
const plainText: Decode<string> = (text) => ({ ok: true, value: text });

export function createHttpApi(options: HttpApiOptions): ZenroApi {
  const fetcher = options.fetch ?? globalThis.fetch.bind(globalThis);
  const call = createHttpCall(options, fetcher);
  const id = encodeURIComponent;

  return {
    ...createHttpWorkspaceApi(call),
    ...createHttpUsageApi(call),
    ...createHttpScheduleApi(call),
    ...createHttpAgentsApi(call),
    ...createHttpAccountsApi(call),
    ...createHttpAgentToolsApi(call),
    ...createHttpChatGroupApi(call),
    ...createHttpWarmApi(call),
    ...createHttpDevicesApi(call),
    ...createHttpPrApi(call),
    ...createHttpPrWriteApi(call),
    ...createHttpQueueApi(call),
    ...createHttpScriptsApi(call),
    ...createHttpWorktreeApi(call),
    ...createLazyTerminalApi(call, {
      baseUrl: options.baseUrl,
      token: options.token,
      fetch: fetcher,
    }),
    ...createHttpPreviewApi(call),
    ...createHttpFilesApi(call),
    ...createHttpFileEditorApi(call),
    ...createHttpFindApi(call),
    ...createHttpProjectSearchApi(call),
    ...createHttpBookmarkApi(call),
    ...createHttpRewindApi(call),
    ...createHttpHandoffApi(call),
    ...createHttpTransferApi(call),
    ...createHttpShareApi(call),
    ...createHttpImportApi(call),
    ...createHttpFavouritesApi(call),
    ...createHttpStashApi(call),
    ...createHttpAgentCommandsApi(call),
    ...createHttpAttachmentApi(call, createBlobCall(options, fetcher)),
    getEnvironment: (signal) =>
      call("GET", "/v1/environment", json(readEnvironmentInfo), undefined, undefined, signal),
    listConversations: () => call("GET", "/v1/conversations", json(readConversationList)),
    createConversation: (body) =>
      call("POST", "/v1/conversations", json(readConversationCreatedReply), body),
    renameConversation: (conversationId, body) =>
      call("POST", chatPath(conversationId, "title"), json(readConversationRenamedReply), body),
    changeSettings: (conversationId, body) =>
      call("POST", chatPath(conversationId, "settings"), json(readChatSettingsReply), body),
    markConversation: (conversationId, change) =>
      call("POST", chatPath(conversationId, "marks"), json(readMarksReply), change),
    listModels: (harness) =>
      call("GET", `/v1/models?${new URLSearchParams({ harness })}`, json(readModelsReply)),
    submitCommand: (conversationId, body) =>
      call("POST", chatPath(conversationId, "commands"), json(readAcceptedReply), body),
    resumeQueue: (conversationId) =>
      call("POST", chatPath(conversationId, "queue/resume"), json(readOkReply), {}),
    resolveCommand: (commandId, body) =>
      call("POST", `/v1/commands/${id(commandId)}/resolve`, json(readOkReply), body),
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
