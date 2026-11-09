import { useRef, useState, type ReactElement } from "react";

import { DotsIcon } from "../art/icon.tsx";
import type { WorktreeStatus } from "../contract/git/worktree-contract.ts";
import { copyText } from "../ui/browser-copy.ts";
import { Menu, type MenuItem } from "../ui/menu.tsx";
import type { WorktreeDialog } from "./actions/worktree-dialogs.tsx";
import {
  worktreeLocalMergeReason,
  worktreeMergeReason,
  worktreeMergesLocally,
} from "./worktree-merge-model.ts";
import { OPEN_FOLDER_HINT, canOpenFolder, openFolder } from "./actions/worktree-folder.ts";

function items(
  worktree: WorktreeStatus,
  onDialog: (dialog: WorktreeDialog) => void,
  onMerge: () => void,
): MenuItem[] {
  const folder = worktree.kind === "folder";
  const mergeReason = worktreeMergesLocally(worktree)
    ? worktreeLocalMergeReason(worktree)
    : worktreeMergeReason(worktree);

  return [
    {
      id: "open-folder",
      label: "Open folder",
      hint: canOpenFolder() ? undefined : OPEN_FOLDER_HINT,
      disabled: !folder || !canOpenFolder(),
      run: () => openFolder(worktree.path),
    },
    { id: "copy-path", label: "Copy path", run: () => void copyText(worktree.path) },
    {
      id: "rename",
      label: "Rename branch…",
      disabled: !folder || worktree.pr_number !== null,
      hint: worktree.pr_number === null ? undefined : "Has a PR",
      run: () => onDialog({ kind: "rename" }),
    },
    {
      id: "merge-base",
      label: "Merge into base…",
      disabled: mergeReason !== null,
      hint: mergeReason ?? undefined,
      run: onMerge,
    },
    {
      id: "force-remove",
      label: "Force remove…",
      danger: true,
      disabled: !folder,
      run: () => onDialog({ kind: "remove", forced: true }),
    },
  ];
}

export function WorktreeItemMenu(props: {
  worktree: WorktreeStatus;
  onDialog(dialog: WorktreeDialog): void;
  onMerge(): void;
}): ReactElement {
  const anchor = useRef<HTMLButtonElement>(null);
  const [open, setOpen] = useState(false);

  return (
    <>
      <button
        ref={anchor}
        type="button"
        className="icon-button small"
        aria-label={`More for ${props.worktree.branch}`}
        aria-haspopup="menu"
        aria-expanded={open}
        onClick={() => setOpen(true)}
      >
        <DotsIcon size={16} />
      </button>
      {open && (
        <Menu
          label={`Actions for ${props.worktree.branch}`}
          items={items(props.worktree, props.onDialog, props.onMerge)}
          anchor={anchor}
          onClose={(refocus) => {
            setOpen(false);

            if (refocus) {
              anchor.current?.focus();
            }
          }}
        />
      )}
    </>
  );
}
