import { serverTextCopy, workspaceErrorCopy } from "../errors/workspace-error-copy.ts";
import type { ApprovalDecision, ApprovalReply } from "../contract/run/approval-contract.ts";
import type { BlockPage } from "../contract/run/block-contract.ts";
import type {
  AgentOptionsChange,
  ChatSettings,
  ChatSettingsReply,
} from "../contract/conversation/chat-settings-contract.ts";
import type { CloneProgressFrame } from "../contract/workspace/clone/clone-progress-contract.ts";
import type { ToolOutputFrame } from "../contract/run/tool-output-contract.ts";
import type { SubmitCommand } from "../contract/run/command-contract.ts";
import type {
  ConversationList,
  CreateConversation,
} from "../contract/conversation/conversation-contract.ts";
import type { ConversationCreatedReply } from "../contract/conversation/conversation-created-contract.ts";
import type {
  ConversationRenamedReply,
  RenameConversation,
} from "../contract/conversation/conversation-rename-contract.ts";
import type {
  MarkChange,
  MarksReply,
} from "../contract/conversation/conversation-marks-contract.ts";
import type { EnvironmentInfo } from "../contract/workspace/environment-info-contract.ts";
import type { MarkhorEvent } from "../contract/run/event-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import type { ModelsReply } from "../contract/agent/model-list-contract.ts";
import type { QuestionAnswerBody, QuestionReply } from "../contract/run/question-contract.ts";
import type {
  AcceptedReply,
  OkReply,
  SendAgainReply,
  ResolveCommand,
} from "../contract/conversation/reply-contract.ts";
import type { SearchResults } from "../contract/conversation/search-contract.ts";
import type { AttachmentApi } from "../attachments/attachment-api.ts";
import type { AgentCommandsApi } from "../composer/slash/agent-commands-api.ts";
import type { StashApi } from "../composer/stash/stash-api.ts";
import type { DevicesApi } from "../devices/devices-api.ts";
import type { TailnetApi } from "../tailnet/tailnet-api.ts";
import type { UpdateApi } from "../update/update-api.ts";
import type { ChatGroupApi } from "../chat-group/chat-group-api.ts";
import type { FileEditorApi } from "../file-editor/file-editor-api.ts";
import type { FilesApi } from "../files/files-api.ts";
import type { ProjectIconApi } from "../projects/icon/project-icon-api.ts";
import type { PublishedThemeApi } from "../theme/published/published-theme-api.ts";
import type { MediaApi } from "../media/media-api.ts";
import type { PagesApi } from "../agent-pages/link/page-api.ts";
import type { FindApi } from "../find/find-api.ts";
import type { HandoffApi } from "../handoff/handoff-api.ts";
import type { TransferApi } from "../transfer/transfer-api.ts";
import type { ProjectSearchApi } from "../project-search/project-search-api.ts";
import type { BookmarkApi } from "../timeline/bookmark-api.ts";
import type { ImportApi } from "../import/import-api.ts";
import type { FavouritesApi } from "../models/favourites-api.ts";
import type { PreviewApi } from "../preview/preview-api.ts";
import type { PrApi } from "../pull-requests/pane/pr-api.ts";
import type { PrWriteApi } from "../pull-requests/write/pr-write-api.ts";
import type { QueueApi } from "../queue/queue-api.ts";
import type { RewindApi } from "../rewind/rewind-api.ts";
import type { AgentToolsApi } from "../agent-tools/agent-tools-api.ts";
import type { AccountsApi } from "../accounts/accounts-api.ts";
import type { AgentsApi } from "../agents/agents-api.ts";
import type { AntigravityApi } from "../antigravity/antigravity-api.ts";
import type { ScheduleApi } from "../schedule/schedule-api.ts";
import type { ScriptsApi } from "../scripts/scripts-api.ts";
import type { ShareApi } from "../share/share-api.ts";
import type { TerminalApi } from "../terminal/terminal-api.ts";
import type { UsageApi } from "../usage/usage-api.ts";
import type { BackgroundTasksApi } from "../background/background-tasks-api.ts";
import type { IdleCompactionApi } from "../cache-notice/idle-compaction-api.ts";
import type { ShelfApi } from "../sidebar/shelve/shelf-api.ts";
import type { BackgroundTasksUpdate } from "../contract/background/background-tasks-contract.ts";
import type { WarmApi } from "../warm/warm-api.ts";
import type { SubagentStopApi } from "../transcript/subagent/subagent-stop-api.ts";
import type { WorktreeApi } from "../worktrees/worktree-api.ts";
import type { ApiResult } from "./api-result.ts";
import type { ConnectionState, StopStream } from "./stream-state.ts";
import type { WorkspaceApi } from "./workspace-api.ts";

export type StreamHandlers = {
  onEvent(event: MarkhorEvent): void;
  /* live only; replace marks a catch-up */
  onToolOutput?(frame: ToolOutputFrame & { replace: boolean }): void;
  /* live only; a clone running on the server */
  onCloneProgress?(frame: CloneProgressFrame): void;
  /* live only; last update wins */
  onBackgroundTasks?(update: BackgroundTasksUpdate): void;
  /* the stream delivered bytes */
  onActivity?(): void;
  /* events of one network chunk; readers update once */
  batch<T>(apply: () => T): T;
  onResync(reason: string): void;
  /* retryInMs: set while a retry is waiting */
  onConnection(state: ConnectionState, retryInMs?: number): void;
  onUnauthorized(): void;
};

export type MarkhorApi = WorkspaceApi &
  UsageApi &
  ScheduleApi &
  AgentsApi &
  AntigravityApi &
  AccountsApi &
  AgentToolsApi &
  ChatGroupApi &
  WarmApi &
  BackgroundTasksApi &
  IdleCompactionApi &
  ShelfApi &
  SubagentStopApi &
  DevicesApi &
  UpdateApi &
  TailnetApi &
  PrApi &
  PrWriteApi &
  QueueApi &
  ScriptsApi &
  WorktreeApi &
  TerminalApi &
  PreviewApi &
  FilesApi &
  ProjectIconApi &
  PublishedThemeApi &
  MediaApi &
  PagesApi &
  FileEditorApi &
  FindApi &
  ProjectSearchApi &
  BookmarkApi &
  RewindApi &
  HandoffApi &
  TransferApi &
  ShareApi &
  ImportApi &
  FavouritesApi &
  StashApi &
  AttachmentApi &
  AgentCommandsApi & {
    getEnvironment(signal?: AbortSignal): Promise<ApiResult<EnvironmentInfo>>;
    listConversations(): Promise<ApiResult<ConversationList>>;
    createConversation(body: CreateConversation): Promise<ApiResult<ConversationCreatedReply>>;
    renameConversation(
      conversationId: string,
      body: RenameConversation,
    ): Promise<ApiResult<ConversationRenamedReply>>;
    changeSettings(
      conversationId: string,
      body: ChatSettings,
    ): Promise<ApiResult<ChatSettingsReply>>;
    changeAgentOptions(
      conversationId: string,
      body: AgentOptionsChange,
    ): Promise<ApiResult<ChatSettingsReply>>;
    markConversation(conversationId: string, change: MarkChange): Promise<ApiResult<MarksReply>>;
    listModels(
      harness: Harness,
      acpAgent?: string | null,
      project?: string | null,
    ): Promise<ApiResult<ModelsReply>>;
    submitCommand(conversationId: string, body: SubmitCommand): Promise<ApiResult<AcceptedReply>>;
    resumeQueue(conversationId: string): Promise<ApiResult<OkReply>>;
    resolveCommand(commandId: string, body: ResolveCommand): Promise<ApiResult<OkReply>>;
    sendAgain(commandId: string): Promise<ApiResult<SendAgainReply>>;
    decideApproval(approvalId: string, body: ApprovalDecision): Promise<ApiResult<ApprovalReply>>;
    answerQuestion(questionId: string, body: QuestionAnswerBody): Promise<ApiResult<QuestionReply>>;
    getBlocks(
      conversationId: string,
      before: number | null,
      signal?: AbortSignal,
    ): Promise<ApiResult<BlockPage>>;
    getBlob(blobId: string): Promise<ApiResult<string>>;
    search(q: string, conversationId?: string, limit?: number): Promise<ApiResult<SearchResults>>;
    streamEvents(after: number, handlers: StreamHandlers): StopStream;
  };

export const PAGE_LIMIT = 100;

const THIS_SERVER = { envLabel: "this server" };

export function describeFailure(result: Exclude<ApiResult<unknown>, { kind: "ok" }>): string {
  return workspaceErrorCopy(result, THIS_SERVER);
}

/* server's own sentence for refusals; shared wording otherwise */
export function describeServerFailure(result: Exclude<ApiResult<unknown>, { kind: "ok" }>): string {
  return serverTextCopy(result, THIS_SERVER);
}

/* a 401 also ends the session */
export function failureMessage(
  result: Exclude<ApiResult<unknown>, { kind: "ok" }>,
  onUnauthorized: () => void,
): string {
  if (result.kind === "rejected" && result.status === 401) {
    onUnauthorized();
  }

  return describeFailure(result);
}
