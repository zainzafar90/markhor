import { lazyWarm } from "../../ui/lazy/lazy-warm.ts";
import type {
  ImportBanner as ImportBannerType,
  TerminalWarning as TerminalWarningType,
} from "../../import/import-banner.tsx";
import type { ScheduleResumeButton as ScheduleResumeButtonType } from "../../schedule/schedule-resume-button.tsx";
import type { TodoPanel as TodoPanelType } from "../../todo/todo-panel.tsx";
import type { TransferChatBanner as TransferChatBannerType } from "../../transfer/transfer-chat-banner.tsx";
import type { WorktreeSetupSection as WorktreeSetupSectionType } from "../../worktrees/setup/worktree-setup-section.tsx";

/* each renders nothing until its data arrives */
const todo = lazyWarm<Parameters<typeof TodoPanelType>[0]>(
  () => import("../../todo/todo-panel.tsx").then((module) => module.TodoPanel),
  { label: "the todo panel", quiet: true, failure: null },
);
const setup = lazyWarm<Parameters<typeof WorktreeSetupSectionType>[0]>(
  () =>
    import("../../worktrees/setup/worktree-setup-section.tsx").then(
      (module) => module.WorktreeSetupSection,
    ),
  { label: "worktree setup", quiet: true, failure: null },
);
const transfer = lazyWarm<Parameters<typeof TransferChatBannerType>[0]>(
  () =>
    import("../../transfer/transfer-chat-banner.tsx").then((module) => module.TransferChatBanner),
  { label: "the transfer banner", quiet: true, failure: null },
);
const imported = lazyWarm<Parameters<typeof ImportBannerType>[0]>(
  () => import("../../import/import-banner.tsx").then((module) => module.ImportBanner),
  { label: "the import banner", quiet: true, failure: null },
);
const warning = lazyWarm<Parameters<typeof TerminalWarningType>[0]>(
  () => import("../../import/import-banner.tsx").then((module) => module.TerminalWarning),
  { label: "the terminal warning", quiet: true, failure: null },
);
const resume = lazyWarm<Parameters<typeof ScheduleResumeButtonType>[0]>(
  () =>
    import("../../schedule/schedule-resume-button.tsx").then(
      (module) => module.ScheduleResumeButton,
    ),
  { label: "the resume button", quiet: true, failure: null },
);
const updates = lazyWarm<Record<string, never>>(
  () => import("../../update/update-notice.tsx").then((module) => module.UpdateNotices),
  { label: "update notices", quiet: true, failure: null },
);

export const TodoPanel = todo.Pane;
export const WorktreeSetupSection = setup.Pane;
export const TransferChatBanner = transfer.Pane;
export const ImportBanner = imported.Pane;
export const TerminalWarning = warning.Pane;
export const ScheduleResumeButton = resume.Pane;
export const UpdateNotices = updates.Pane;

export function loadConditionalChunks(): Promise<unknown> {
  return Promise.all([
    todo.load(),
    setup.load(),
    transfer.load(),
    imported.load(),
    warning.load(),
    resume.load(),
    updates.load(),
  ]);
}
