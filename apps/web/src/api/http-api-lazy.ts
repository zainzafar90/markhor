import type { AccountsApi } from "../accounts/accounts-api.ts";
import type { AgentToolsApi } from "../agent-tools/agent-tools-api.ts";
import type { AgentsApi } from "../agents/agents-api.ts";
import type { AntigravityApi } from "../antigravity/antigravity-api.ts";
import type { DevicesApi } from "../devices/devices-api.ts";
import type { FileEditorApi } from "../file-editor/file-editor-api.ts";
import type { HandoffApi } from "../handoff/handoff-api.ts";
import type { ImportApi } from "../import/import-api.ts";
import type { PrApi } from "../pull-requests/pane/pr-api.ts";
import type { PrWriteApi } from "../pull-requests/write/pr-write-api.ts";
import type { ScheduleApi } from "../schedule/schedule-api.ts";
import type { ScriptsApi } from "../scripts/scripts-api.ts";
import type { ShareApi } from "../share/share-api.ts";
import type { TransferApi } from "../transfer/transfer-api.ts";
import type { WorktreeApi } from "../worktrees/worktree-api.ts";
import type { WorkspaceGitApi } from "./workspace-api.ts";
import type { HttpCall } from "./http-call.ts";
import { createLazyApi } from "./lazy-api.ts";

type LazyClients = AccountsApi &
  AgentToolsApi &
  AgentsApi &
  AntigravityApi &
  DevicesApi &
  FileEditorApi &
  HandoffApi &
  ImportApi &
  PrApi &
  PrWriteApi &
  ScheduleApi &
  ScriptsApi &
  ShareApi &
  TransferApi &
  WorktreeApi &
  WorkspaceGitApi;

export function createLazyClients(call: HttpCall): LazyClients {
  return {
    ...createLazyApi<AccountsApi>(
      {
        listAccounts: true,
        settleAccounts: true,
        addAccount: true,
        renameAccount: true,
        removeAccount: true,
      },
      () => import("../accounts/accounts-api.ts").then((m) => m.createHttpAccountsApi(call)),
    ),
    ...createLazyApi<AgentToolsApi>({ getAgentTools: true, setAgentTools: true }, () =>
      import("../agent-tools/agent-tools-api.ts").then((m) => m.createHttpAgentToolsApi(call)),
    ),
    ...createLazyApi<AgentsApi>(
      { listAgents: true, getAgentUpdate: true, startAgentUpdate: true },
      () => import("../agents/agents-api.ts").then((m) => m.createHttpAgentsApi(call)),
    ),
    ...createLazyApi<AntigravityApi>(
      {
        getAntigravity: true,
        installAntigravity: true,
        signInAntigravity: true,
        completeAntigravity: true,
        cancelAntigravity: true,
      },
      () =>
        import("../antigravity/antigravity-api.ts").then((m) => m.createHttpAntigravityApi(call)),
    ),
    ...createLazyApi<DevicesApi>(
      {
        getDevices: true,
        renameDevice: true,
        switchDeviceTerminal: true,
        switchDevicePreview: true,
        switchDeviceHub: true,
        revokeDevice: true,
        createPairingLink: true,
      },
      () => import("../devices/devices-api.ts").then((m) => m.createHttpDevicesApi(call)),
    ),
    ...createLazyApi<FileEditorApi>(
      {
        writeFile: true,
        createFile: true,
        renameFile: true,
        getFileEdits: true,
        setFileEdits: true,
      },
      () =>
        import("../file-editor/file-editor-api.ts").then((m) => m.createHttpFileEditorApi(call)),
    ),
    ...createLazyApi<HandoffApi>({ switchAgent: true, getHandoff: true }, () =>
      import("../handoff/handoff-api.ts").then((m) => m.createHttpHandoffApi(call)),
    ),
    ...createLazyApi<ImportApi>(
      {
        importCandidates: true,
        listSessions: true,
        importSession: true,
        getImportStatus: true,
        getTodos: true,
      },
      () => import("../import/import-api.ts").then((m) => m.createHttpImportApi(call)),
    ),
    ...createLazyApi<PrApi>(
      { getPrList: true, getPrDetail: true, getPrChecks: true, getPrTeams: true, getPrPatch: true },
      () => import("../pull-requests/pane/pr-api.ts").then((m) => m.createHttpPrApi(call)),
    ),
    ...createLazyApi<PrWriteApi>(
      {
        writePr: true,
        openPrChat: true,
        getPrDrafts: true,
        putPrDraft: true,
        discardPrDraft: true,
      },
      () =>
        import("../pull-requests/write/pr-write-api.ts").then((m) => m.createHttpPrWriteApi(call)),
    ),
    ...createLazyApi<ScheduleApi>(
      {
        listScheduleTasks: true,
        createScheduleTask: true,
        updateScheduleTask: true,
        setScheduleEnabled: true,
        runScheduleTaskNow: true,
        deleteScheduleTask: true,
        listScheduleRuns: true,
        getResumeOffer: true,
        resumeAtReset: true,
      },
      () => import("../schedule/schedule-api.ts").then((m) => m.createHttpScheduleApi(call)),
    ),
    ...createLazyApi<ScriptsApi>(
      {
        getProjectScripts: true,
        getProjectFile: true,
        setProjectScripts: true,
        listScriptRuns: true,
        startScriptRun: true,
        stopScriptRun: true,
      },
      () => import("../scripts/scripts-api.ts").then((m) => m.createHttpScriptsApi(call)),
    ),
    ...createLazyApi<ShareApi>({ exportChat: true }, () =>
      import("../share/share-api.ts").then((m) => m.createHttpShareApi(call)),
    ),
    ...createLazyApi<TransferApi>(
      {
        previewMove: true,
        startMove: true,
        getMove: true,
        resolveMove: true,
        cancelMove: true,
      },
      () => import("../transfer/transfer-api.ts").then((m) => m.createHttpTransferApi(call)),
    ),
    ...createLazyApi<WorkspaceGitApi>(
      {
        listWorktrees: true,
        removeWorktree: true,
        getDiff: true,
        getTurnDiffs: true,
        getTurnDiff: true,
        getTurnPatch: true,
        publish: true,
        gitStatus: true,
        gitRefresh: true,
        gitBranches: true,
        gitMergeOptions: true,
        gitAction: true,
      },
      () =>
        import("./workspace/http-workspace-git-api.ts").then((m) =>
          m.createHttpWorkspaceGitApi(call),
        ),
    ),
    ...createLazyApi<WorktreeApi>(
      {
        listBases: true,
        listReusableWorktrees: true,
        getWorktreeSettings: true,
        setWorktreeSettings: true,
        getEnvCopy: true,
        setEnvCopy: true,
        getNewChats: true,
        setNewChats: true,
        getMergeMethod: true,
        setMergeMethod: true,
        renameBranch: true,
        forceRemoveWorktree: true,
        cleanupWorktrees: true,
        getWorktreeSetup: true,
        cancelWorktreeSetup: true,
        rerunWorktreeSetup: true,
        moveToLocal: true,
        moveToWorktree: true,
      },
      () => import("../worktrees/worktree-api.ts").then((m) => m.createHttpWorktreeApi(call)),
    ),
  };
}
