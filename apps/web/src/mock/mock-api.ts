import type { MarkhorApi } from "../api/markhor-api.ts";
import type { ApiResult } from "../api/api-result.ts";
import type { AcceptedReply } from "../contract/conversation/reply-contract.ts";
import { createMockStreams, type MockNetwork } from "./mock-api-stream.ts";
import { createMockServer, type MockServer, type MockServerOptions } from "./mock-server.ts";
import { mockAgentToolsApi } from "./mock-agent-tools.ts";
import { mockAccountsApi } from "./mock-accounts.ts";
import { mockAgentsApi } from "./mock-agents.ts";
import { mockAntigravityApi } from "./mock-antigravity.ts";
import { mockAgentCommandsApi } from "./mock-agent-commands.ts";
import { mockAttachmentApi } from "./mock-attachments.ts";
import { mockPagesApi } from "./page/mock-pages.ts";
import { mockChatGroupApi } from "./mock-chat-group-api.ts";
import { mockFavouritesApi } from "./mock-favourites.ts";
import { mockFileEditorApi } from "./mock-file-editor.ts";
import { mockFilesApi } from "./mock-files.ts";
import { mockProjectIconApi } from "../projects/icon/project-icon-mock.ts";
import { mockPublishedThemeApi } from "../theme/published/published-theme-mock.ts";
import { mockBookmarkApi } from "./mock-bookmarks.ts";
import { mockFindApi } from "./mock-find.ts";
import { mockHandoffApi } from "./mock-handoff.ts";
import { createMockHub, type MockHub, type MockHubOptions } from "./mock-transfer-hub.ts";
import { mockTransferApi } from "./mock-transfer.ts";
import { mockShareApi } from "./mock-share.ts";
import { mockPrApi } from "./mock-pr-api.ts";
import { mockPrWriteApi } from "./mock-pr-write-api.ts";
import { mockProjectSearchApi } from "./mock-project-search.ts";
import { mockImportApi } from "./mock-import.ts";
import { mockScheduleApi } from "./mock-schedule-api.ts";
import { mockScriptsApi } from "./mock-scripts.ts";
import { mockStashApi } from "./mock-stash.ts";
import { mockPreviewApi } from "./mock-preview.ts";
import { mockTerminalApi } from "./mock-terminal.ts";
import { mockQueueApi } from "./mock-queue-edit.ts";
import { mockRewindApi } from "./mock-rewind.ts";
import { mockUsageApi } from "./mock-usage.ts";
import { defaultDevices, mockDevicesApi, type MockDevicesOptions } from "./mock-devices.ts";
import { mockTailnetApi } from "../tailnet/tailnet-mock.ts";
import { mockUpdateApi } from "./mock-update.ts";
import { mockBackgroundApi } from "./background/mock-background.ts";
import { mockIdleCompactionApi } from "./background/mock-idle-compaction.ts";
import { mockShelfApi } from "./background/mock-shelf.ts";
import { mockWarmApi } from "./mock-warm.ts";
import { mockSubagentStopApi } from "./subagent/mock-subagent-stop.ts";
import { mockWorkspaceApi } from "./workspace/mock-workspace-api.ts";
import { mockWorktreeApi } from "./workspace/mock-worktree-api.ts";

export type MockApi = MarkhorApi & {
  server: MockServer;
  hub: MockHub;
  network(): MockNetwork;
  setNetwork(patch: Partial<MockNetwork>): void;
  restoreJournal(): void;
};

const LOST: ApiResult<never> = {
  kind: "unknown",
  reason: "network error: mock connection dropped",
};

type MockApiOptions = MockServerOptions &
  MockHubOptions & { latencyMs?: number; devices?: MockDevicesOptions };

import { mockStopMode, stalledInterrupt } from "./stop/mock-stop-mode.ts";

export function createMockApi(options: MockApiOptions): MockApi {
  const server = createMockServer(options);
  const hub = createMockHub(options);
  let network: MockNetwork = { latencyMs: options.latencyMs ?? 0, mode: "online" };

  const wait = (): Promise<void> =>
    new Promise((resolve) => setTimeout(resolve, network.latencyMs));

  async function read<T>(run: () => ApiResult<T> | Promise<ApiResult<T>>): Promise<ApiResult<T>> {
    await wait();

    return network.mode === "offline" ? LOST : run();
  }

  async function write<T>(run: () => ApiResult<T> | Promise<ApiResult<T>>): Promise<ApiResult<T>> {
    await wait();

    if (network.mode === "offline" || network.mode === "drop_before_commit") {
      return LOST;
    }

    const result = await run();

    return network.mode === "drop_after_commit" ? LOST : result;
  }

  const { streams, streamEvents } = createMockStreams(server, () => network);

  return {
    ...mockWorkspaceApi(server.journal, read, write),
    ...mockWorktreeApi(server.journal, read, write, options.devices ?? defaultDevices()),
    ...mockUsageApi(server.journal, read),
    ...mockScheduleApi(server.journal, read, write, options.stepDelayMs),
    ...mockAgentsApi(server.journal, read, write),
    ...mockAntigravityApi(server.journal, read, write),
    ...mockAccountsApi(server.journal, read, write),
    ...mockAgentToolsApi(server.journal, read, write),
    ...mockChatGroupApi(server.journal, read, write, server.drain),
    ...mockPrApi(server.journal, read),
    ...mockPrWriteApi(server.journal, read, write, server.createConversation),
    ...mockWarmApi(server.journal, read, write),
    ...mockBackgroundApi(server.journal, read, write),
    ...mockIdleCompactionApi(server.journal, read, write),
    ...mockShelfApi(server.journal, read, write),
    ...mockSubagentStopApi(),
    ...mockDevicesApi(server.journal, read, write, options.devices ?? defaultDevices()),
    ...mockUpdateApi(server.journal, read, write, options.devices ?? defaultDevices()),
    ...mockTailnetApi(read, write),
    ...mockQueueApi(server.journal, write, server.drain),
    ...mockScriptsApi(server.journal, read, write),
    ...mockTerminalApi(server.journal, read, write),
    ...mockPreviewApi(server.journal, read, write),
    ...mockFilesApi(server.journal, read),
    ...mockPagesApi(server.journal, read),
    ...mockProjectIconApi(server.journal, read, write),
    ...mockPublishedThemeApi(server.journal, read, write),
    ...mockFileEditorApi(server.journal, read, write),
    ...mockFindApi(server.journal, read),
    ...mockProjectSearchApi(server.journal, read),
    ...mockBookmarkApi(server.journal, read, write),
    ...mockRewindApi(server.journal, read, write),
    ...mockHandoffApi(server.journal, read, write),
    ...mockTransferApi(hub, server.journal, read, write),
    ...mockShareApi(server.journal, read),
    ...mockImportApi(server.journal, read, write),
    ...mockFavouritesApi(server.journal, read, write),
    ...mockStashApi(server.journal, read, write),
    ...mockAgentCommandsApi(server.journal, read),
    ...mockAttachmentApi(server.journal, read, write),
    server,
    hub,
    network: () => network,
    setNetwork(patch) {
      network = { ...network, ...patch };
      streams.forEach((stream) => stream.onNetwork());
    },
    restoreJournal() {
      server.journal.generation += 1;
      [...streams].forEach((stream) => stream.onRestore());
    },
    getEnvironment: () => read(() => ({ kind: "ok", status: 200, value: server.environment() })),
    listConversations: () =>
      read(() => ({ kind: "ok", status: 200, value: server.listConversations() })),
    createConversation: (body) => write(() => server.createConversation(body)),
    renameConversation: (conversationId, body) =>
      write(() => server.renameConversation(conversationId, body)),
    changeSettings: (conversationId, body) =>
      write(() => server.changeSettings(conversationId, body)),
    changeAgentOptions: (conversationId, body) =>
      write(() => server.changeAgentOptions(conversationId, body)),
    markConversation: (conversationId, change) =>
      write(() => server.markConversation(conversationId, change)),
    listModels: (harness) => read(() => server.listModels(harness)),
    submitCommand: (conversationId, body) => {
      const stop = body.kind === "interrupt" ? mockStopMode() : null;
      const submit = (): Promise<ApiResult<AcceptedReply>> =>
        write(() => server.submitCommand(conversationId, body));

      return stop === null ? submit() : stalledInterrupt(stop, server.journal, submit);
    },
    resumeQueue: (conversationId) => write(() => server.resumeQueue(conversationId)),
    resolveCommand: (commandId, body) => write(() => server.resolveCommand(commandId, body)),
    sendAgain: (commandId) => write(() => server.sendAgain(commandId)),
    decideApproval: (approvalId, body) => write(() => server.decideApproval(approvalId, body)),
    answerQuestion: (questionId, body) => write(() => server.answerQuestion(questionId, body)),
    getBlocks: (conversationId, before) => read(() => server.getBlocks(conversationId, before)),
    getBlob: (blobId) => read(() => server.getBlob(blobId)),
    search: (q, conversationId, limit) =>
      read(() => server.search(q, conversationId ?? null, limit ?? null)),
    streamEvents,
  };
}
