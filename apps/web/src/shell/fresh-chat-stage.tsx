import type { ReactElement, ReactNode } from "react";

import { useGitStatus } from "../git/use-git-status.ts";
import { branchChipParts } from "../worktrees/chip/branch-chip-model.ts";
import { MarkhorMark } from "../art/markhor-mark.tsx";
import { BranchIcon, FileIcon } from "../art/icon.tsx";
import { ProjectFileGlyph } from "../projects/icon/project-glyph.tsx";
import type { ChatWorkspace } from "./chat-workspace.ts";
import "../styles/fresh-chat.css";

export function FreshHeadline(): ReactElement {
  return (
    <>
      <MarkhorMark className="fresh-mark" size={44} />
      <h2 className="fresh-headline">What should we work on?</h2>
    </>
  );
}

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
          <ProjectFileGlyph projectId={project.project_id} size={14} />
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

/* one tree slot so a send never remounts */
export function ComposerDock(props: { fresh: boolean; children: ReactNode }): ReactElement {
  return (
    <div className="composer-dock" data-fresh={props.fresh ? "true" : undefined}>
      {props.children}
    </div>
  );
}
