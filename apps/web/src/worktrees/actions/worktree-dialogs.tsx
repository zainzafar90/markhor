import { useState, type ReactElement } from "react";

import type { AppSession } from "../../app/app-session.ts";
import type { WorktreeStatus } from "../../contract/worktree-contract.ts";
import { MoveFolderDialog, type MoveDirection } from "./move-folder-dialog.tsx";
import { RemoveWorktreeDialog } from "./remove-worktree-dialog.tsx";
import { RenameBranchDialog } from "./rename-branch-dialog.tsx";

export type WorktreeDialog =
  | { kind: "none" }
  | { kind: "rename" }
  | { kind: "move"; direction: MoveDirection }
  | { kind: "remove"; forced?: boolean };

export function useWorktreeDialog(): [WorktreeDialog, (next: WorktreeDialog) => void] {
  return useState<WorktreeDialog>({ kind: "none" });
}

/* one place for the dialogs the chip, Details and the list open */
export function WorktreeDialogs(props: {
  dialog: WorktreeDialog;
  session: AppSession;
  conversationId: string;
  worktree: WorktreeStatus | null;
  onClose(): void;
}): ReactElement | null {
  const { dialog, session, worktree } = props;

  if (dialog.kind === "move") {
    return (
      <MoveFolderDialog
        session={session}
        conversationId={props.conversationId}
        direction={dialog.direction}
        onClose={props.onClose}
      />
    );
  }

  if (worktree === null) {
    return null;
  }

  if (dialog.kind === "rename") {
    return (
      <RenameBranchDialog
        session={session}
        worktreeId={worktree.worktree_id}
        conversationId={props.conversationId}
        projectId={worktree.project_id}
        branch={worktree.branch}
        onClose={props.onClose}
      />
    );
  }

  return dialog.kind === "remove" ? (
    <RemoveWorktreeDialog
      session={session}
      worktree={worktree}
      startForced={dialog.forced}
      onClose={props.onClose}
    />
  ) : null;
}
