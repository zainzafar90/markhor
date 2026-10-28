import type { ApiResult, StreamHandlers, ZenroApi } from "../api/zenro-api.ts";
import { createMockServer, type MockServer, type MockServerOptions } from "./mock-server.ts";
import { mockAgentToolsApi } from "./mock-agent-tools.ts";
import { mockAccountsApi } from "./mock-accounts.ts";
import { mockAgentsApi } from "./mock-agents.ts";
import { mockAgentCommandsApi } from "./mock-agent-commands.ts";
import { mockAttachmentApi } from "./mock-attachments.ts";
import { mockChatGroupApi } from "./mock-chat-group-api.ts";
import { mockFavouritesApi } from "./mock-favourites.ts";
import { mockFileEditorApi } from "./mock-file-editor.ts";
import { mockFilesApi } from "./mock-files.ts";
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
import { mockDevicesApi, type MockDevicesOptions } from "./mock-devices.ts";
import { mockWarmApi } from "./mock-warm.ts";
import { mockWorkspaceApi } from "./workspace/mock-workspace-api.ts";

export type MockNetworkMode = "online" | "offline" | "drop_before_commit" | "drop_after_commit";

export type MockNetwork = { latencyMs: number; mode: MockNetworkMode };

export type MockApi = ZenroApi & {
  server: MockServer;
  /* peers this server reaches as a hub, and its moves */
  hub: MockHub;
  network(): MockNetwork;
  setNetwork(patch: Partial<MockNetwork>): void;
  restoreJournal(): void;
};

type StreamControl = { onNetwork(): void; onRestore(): void };

const LOST: ApiResult<never> = {
  kind: "unknown",
  reason: "network error: mock connection dropped",
};

/* ?devices=guest shows the read-only view */
function asksForGuestDevices(): boolean {
  return new URLSearchParams(globalThis.location?.search ?? "").get("devices") === "guest";
}

export type MockApiOptions = MockServerOptions &
  MockHubOptions & { latencyMs?: number; devices?: MockDevicesOptions };

export function createMockApi(options: MockApiOptions): MockApi {
  const server = createMockServer(options);
  const hub = createMockHub(options);
  const streams = new Set<StreamControl>();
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

  function streamEvents(after: number, handlers: StreamHandlers): () => void {
    let cursor = after;
    let connected = false;
    let stopped = false;
    let scheduled = false;

    function flush(): void {
      scheduled = false;

      for (const event of server.journal.events.slice(cursor)) {
        if (!connected || stopped) {
          return;
        }

        cursor += 1;
        handlers.onEvent(event);
      }
    }

    function schedule(): void {
      if (!scheduled) {
        scheduled = true;
        setTimeout(flush, network.latencyMs);
      }
    }

    function sync(): void {
      connected = network.mode !== "offline";
      handlers.onConnection(connected ? "connected" : "offline");
      schedule();
    }

    const control: StreamControl = {
      onNetwork: () => setTimeout(() => !stopped && sync(), network.latencyMs),
      onRestore: () => {
        stop();
        handlers.onResync("journal generation changed");
      },
    };

    function stop(): void {
      stopped = true;
      streams.delete(control);
      server.journal.listeners.delete(schedule);
    }

    streams.add(control);
    server.journal.listeners.add(schedule);
    control.onNetwork();

    return stop;
  }

  return {
    ...mockWorkspaceApi(server.journal, read, write),
    ...mockUsageApi(server.journal, read),
    ...mockScheduleApi(server.journal, read, write, options.stepDelayMs),
    ...mockAgentsApi(server.journal, read, write),
    ...mockAccountsApi(server.journal, read, write),
    ...mockAgentToolsApi(server.journal, read, write),
    ...mockChatGroupApi(server.journal, read, write, server.drain),
    ...mockPrApi(server.journal, read),
    ...mockPrWriteApi(server.journal, read, write),
    ...mockWarmApi(server.journal, read, write),
    ...mockDevicesApi(
      server.journal,
      read,
      write,
      options.devices ?? { owner: !asksForGuestDevices() },
    ),
    ...mockQueueApi(server.journal, write, server.drain),
    ...mockScriptsApi(server.journal, read, write),
    ...mockTerminalApi(server.journal, read, write),
    ...mockPreviewApi(server.journal, read, write),
    ...mockFilesApi(server.journal, read),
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
    markConversation: (conversationId, change) =>
      write(() => server.markConversation(conversationId, change)),
    listModels: (harness) => read(() => server.listModels(harness)),
    submitCommand: (conversationId, body) =>
      write(() => server.submitCommand(conversationId, body)),
    resumeQueue: (conversationId) => write(() => server.resumeQueue(conversationId)),
    resolveCommand: (commandId, body) => write(() => server.resolveCommand(commandId, body)),
    decideApproval: (approvalId, body) => write(() => server.decideApproval(approvalId, body)),
    answerQuestion: (questionId, body) => write(() => server.answerQuestion(questionId, body)),
    getBlocks: (conversationId, before) => read(() => server.getBlocks(conversationId, before)),
    getBlob: (blobId) => read(() => server.getBlob(blobId)),
    search: (q, conversationId, limit) =>
      read(() => server.search(q, conversationId ?? null, limit ?? null)),
    streamEvents,
  };
}
