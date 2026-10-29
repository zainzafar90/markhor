import type { WorktreeStatus } from "../../contract/worktree-contract.ts";
import type { MenuItem } from "../../ui/menu.tsx";
import type { WorktreeDialog } from "../actions/worktree-dialogs.tsx";
import { OPEN_FOLDER_HINT } from "../actions/worktree-folder.ts";

export type BranchMenuInputs = {
  branch: string;
  /* null: the chat works in the project checkout */
  worktree: WorktreeStatus | null;
  /* a git project the chat could move out of */
  inProject: boolean;
  folderOpenable: boolean;
  onCopy(): void;
  onOpenFolder(): void;
  onDialog(dialog: WorktreeDialog): void;
};

function worktreeItems(inputs: BranchMenuInputs, worktree: WorktreeStatus): MenuItem[] {
  const renamed = worktree.pr_number !== null;

  return [
    {
      id: "rename",
      label: "Rename branch…",
      hint: renamed ? "Has a PR" : undefined,
      disabled: renamed,
      run: () => inputs.onDialog({ kind: "rename" }),
    },
    {
      id: "move-local",
      label: "Move to local checkout…",
      run: () => inputs.onDialog({ kind: "move", direction: "local" }),
    },
    {
      id: "remove",
      label: "Remove worktree…",
      danger: true,
      run: () => inputs.onDialog({ kind: "remove" }),
    },
  ];
}

/* worktree chats rename, move home or remove; local ones move out */
export function branchMenuItems(inputs: BranchMenuInputs): MenuItem[] {
  const { worktree } = inputs;
  const folder: MenuItem = {
    id: "open-folder",
    label: "Open folder",
    hint: inputs.folderOpenable ? undefined : OPEN_FOLDER_HINT,
    disabled: !inputs.folderOpenable,
    run: inputs.onOpenFolder,
  };
  const copy: MenuItem = { id: "copy", label: "Copy branch name", run: inputs.onCopy };

  if (worktree?.kind === "folder") {
    return [copy, folder, ...worktreeItems(inputs, worktree)];
  }

  const out: MenuItem[] = inputs.inProject
    ? [
        {
          id: "move-worktree",
          label: "Move to a new worktree…",
          run: () => inputs.onDialog({ kind: "move", direction: "worktree" }),
        },
      ]
    : [];

  return [copy, folder, ...out];
}
