import { useMemo, useRef, useState, type ReactElement } from "react";

import { useAppSession } from "../../app/app-context.tsx";
import { BranchIcon } from "../../art/icon.tsx";
import type { GitStatusReply } from "../../contract/git/git-status-contract.ts";
import type { WorktreeStatus } from "../../contract/git/worktree-contract.ts";
import { withMenuIcons } from "../../art/menu-icons.tsx";
import { Menu } from "../../ui/menu.tsx";
import { settingsView, useMainView } from "../../shell/use-main-view.ts";
import { copyText } from "../../ui/browser-copy.ts";
import { branchChipLabel, branchChipParts } from "./branch-chip-model.ts";
import { branchMenuItems } from "./branch-menu-items.ts";
import { canOpenFolder, openFolder } from "../actions/worktree-folder.ts";
import { WorktreeDialogs, useWorktreeDialog } from "../actions/worktree-dialogs.tsx";
import "../../styles/desktop-header.css";
import "./worktree-chip.css";
import { ArrowIcon } from "../../art/arrow-icons.tsx";

export function BranchChip(props: {
  conversationId: string;
  status: GitStatusReply | null;
  worktree: WorktreeStatus | null;
  inProject: boolean;
  onOpenDetails(): void;
}): ReactElement | null {
  const session = useAppSession();
  const anchor = useRef<HTMLButtonElement>(null);
  const [open, setOpen] = useState(false);
  const [dialog, setDialog] = useWorktreeDialog();
  const [, showView] = useMainView();
  const { status, worktree } = props;
  const parts = branchChipParts(status, worktree);
  const folder = worktree?.kind === "folder" ? worktree.path : (status?.folder ?? null);
  const items = useMemo(
    () => [
      ...branchMenuItems({
        branch: parts?.branch ?? "",
        worktree,
        inProject: props.inProject,
        folderOpenable: canOpenFolder() && folder !== null,
        onCopy: () => void copyText(parts?.branch ?? ""),
        onOpenFolder: () => folder !== null && openFolder(folder),
        onDialog: setDialog,
      }),
      { id: "details", label: "Show details", divided: true, run: props.onOpenDetails },
      {
        id: "worktree-settings",
        label: "Worktree settings",
        divided: true,
        run: () => showView(settingsView("worktrees", { envKey: session.environment.key })),
      },
    ],
    [parts?.branch, worktree, props, folder, setDialog, showView, session.environment.key],
  );

  if (parts === null) {
    return null;
  }

  return (
    <>
      <button
        ref={anchor}
        type="button"
        className="header-chip header-chip-mono branch-chip"
        data-worktree={worktree?.kind === "folder" ? "true" : undefined}
        title={branchChipLabel(parts)}
        aria-label={`${branchChipLabel(parts)}. Branch actions`}
        aria-haspopup="menu"
        aria-expanded={open}
        onClick={() => setOpen(true)}
      >
        <BranchIcon size={13} />
        <span className="header-chip-name" aria-hidden="true">
          {parts.branch}
        </span>
        {parts.ahead > 0 && (
          <span className="branch-count" aria-hidden="true">
            <ArrowIcon to="up" size={10} />
            {parts.ahead}
          </span>
        )}
        {parts.behind > 0 && (
          <span className="branch-count" aria-hidden="true">
            <ArrowIcon to="down" size={10} />
            {parts.behind}
          </span>
        )}
        {parts.dirty && <span className="branch-dot" aria-hidden="true" />}
        {parts.pr !== null && <span aria-hidden="true">#{parts.pr}</span>}
      </button>
      {open && (
        <Menu
          label="Branch actions"
          items={withMenuIcons(items)}
          anchor={anchor}
          onClose={(refocus) => {
            setOpen(false);

            if (refocus) {
              anchor.current?.focus();
            }
          }}
        />
      )}
      <WorktreeDialogs
        dialog={dialog}
        session={session}
        conversationId={props.conversationId}
        worktree={worktree}
        onClose={() => setDialog({ kind: "none" })}
      />
    </>
  );
}
