import type { WorktreeStatus } from "../contract/git/worktree-contract.ts";
import type { MenuItem } from "../ui/menu.tsx";
import type { WorktreeDialog } from "../worktrees/actions/worktree-dialogs.tsx";
import {
  OPEN_FOLDER_UNAVAILABLE,
  canOpenFolder,
  openFolder,
} from "../worktrees/actions/worktree-folder.ts";

export function worktreeMenuItems(
  worktree: WorktreeStatus | null,
  setDialog: (dialog: WorktreeDialog) => void,
  setup: { busy: boolean; run(): void },
): MenuItem[] {
  if (worktree?.kind !== "folder") {
    return [
      {
        id: "move",
        label: "Move to a new worktree",
        run: () => setDialog({ kind: "move", direction: "worktree" }),
      },
    ];
  }

  const openable = canOpenFolder();

  return [
    {
      id: "open",
      label: "Open folder",
      hint: openable ? undefined : OPEN_FOLDER_UNAVAILABLE,
      disabled: !openable,
      run: () => openFolder(worktree.path),
    },
    { id: "setup", label: "Re-run setup", disabled: setup.busy, run: setup.run },
    {
      id: "rename",
      label: "Rename branch",
      hint: worktree.pr_number === null ? undefined : "A PR exists, so the name is fixed.",
      disabled: worktree.pr_number !== null,
      run: () => setDialog({ kind: "rename" }),
    },
    {
      id: "move",
      label: "Move to local",
      run: () => setDialog({ kind: "move", direction: "local" }),
    },
    { id: "remove", label: "Remove", danger: true, run: () => setDialog({ kind: "remove" }) },
  ];
}
