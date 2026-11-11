import { useQuery } from "@tanstack/react-query";
import type { ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { BranchIcon } from "../art/icon.tsx";
import { ProjectFileGlyph } from "../projects/icon/project-glyph.tsx";
import { ContextIndicator } from "../context/context-indicator.tsx";
import { diffQuery } from "../git/use-diff.ts";
import type { ChatWorkspace } from "../shell/chat-workspace.ts";
import "../styles/composer-context.css";

/* branch shows once known; diff fills it in */
function WorkspaceChips(props: {
  conversationId: string;
  workspace: ChatWorkspace;
}): ReactElement | null {
  const session = useAppSession();
  const { project, worktree, multiEnv, envLabel } = props.workspace;
  const cached = useQuery({ ...diffQuery(session, props.conversationId), enabled: false });
  const diffBranch = cached.data?.kind === "ok" ? cached.data.diff.branch : null;
  const branch = worktree?.branch ?? diffBranch;

  if (project === null && !multiEnv) {
    return null;
  }

  return (
    <span className="composer-chips">
      {multiEnv && <span className="composer-chip composer-chip-env">{envLabel}</span>}
      {project && (
        <span className="composer-chip" title={project.path}>
          <ProjectFileGlyph projectId={project.project_id} size={13} />
          {project.name}
        </span>
      )}
      {branch && (
        <span className="composer-chip composer-chip-mono" title="Branch">
          <BranchIcon size={13} />
          {branch}
        </span>
      )}
      {worktree?.kind === "folder" && <span className="badge badge-blue">Worktree</span>}
    </span>
  );
}

export function ComposerContext(props: {
  conversationId: string;
  workspace: ChatWorkspace;
}): ReactElement {
  return (
    <div className="composer-context">
      <WorkspaceChips conversationId={props.conversationId} workspace={props.workspace} />
      <ContextIndicator
        conversationId={props.conversationId}
        listed={props.workspace.summary !== null}
      />
    </div>
  );
}
