import type { ReactElement, ReactNode } from "react";

import { useGitStatus } from "../git/use-git-status.ts";
import { branchChipParts } from "../worktrees/chip/branch-chip-model.ts";
import { BranchIcon, FileIcon, FolderIcon } from "../art/icon.tsx";
import type { ChatWorkspace } from "./chat-workspace.ts";
import "../styles/fresh-chat.css";

/* the headline above the box, before the chat has started */
export function FreshHeadline(): ReactElement {
  return <h2 className="fresh-headline">What should we work on?</h2>;
}

/* one slim row under the box: project, branch, files */
export function FreshRow(props: {
  conversationId: string;
  workspace: ChatWorkspace;
  onOpenFiles(): void;
}): ReactElement {
  const { project, worktree } = props.workspace;
  const git = useGitStatus(props.conversationId, project !== null);
  const branch = branchChipParts(git.status, worktree)?.branch ?? null;

  return (
    <div className="fresh-row">
      {project && (
        <span className="fresh-item" title={project.path}>
          <FolderIcon size={14} />
          {project.name}
        </span>
      )}
      {branch && (
        <span className="fresh-item fresh-mono" title="Branch">
          <BranchIcon size={14} />
          {branch}
        </span>
      )}
      <button type="button" className="fresh-item fresh-button" onClick={props.onOpenFiles}>
        <FileIcon size={14} />
        Files
      </button>
    </div>
  );
}

/* keeps the box in one tree slot, so a send never remounts it */
export function ComposerDock(props: { fresh: boolean; children: ReactNode }): ReactElement {
  return (
    <div className="composer-dock" data-fresh={props.fresh ? "true" : undefined}>
      {props.children}
    </div>
  );
}
