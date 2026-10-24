import { useQuery } from "@tanstack/react-query";
import { useSyncExternalStore, type ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { BranchIcon, FolderIcon } from "../art/icon.tsx";
import type { Harness } from "../contract/harness-contract.ts";
import { diffQuery } from "../git/use-diff.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import type { ChatWorkspace } from "../shell/chat-workspace.ts";
import "../styles/composer-footer.css";
import type { TranscriptStore } from "../transcript/transcript-store.ts";

/* branch shows once known; the diff fills it in */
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
      {multiEnv && <span className="composer-chip">{envLabel}</span>}
      {project && (
        <span className="composer-chip" title={project.path}>
          <FolderIcon size={13} />
          {project.name}
        </span>
      )}
      {branch && (
        <span className="composer-chip composer-chip-mono" title="Branch">
          <BranchIcon size={13} />
          {branch}
        </span>
      )}
      {worktree?.kind === "folder" && (
        <span className="composer-chip composer-chip-tag">Worktree</span>
      )}
    </span>
  );
}

/* model shows once a run starts here */
export function ComposerFooter(props: {
  store: TranscriptStore;
  conversationId: string;
  harness: Harness | null;
  workspace: ChatWorkspace;
}): ReactElement | null {
  const { store, harness } = props;
  const model = useSyncExternalStore(store.blocks.subscribeAny, store.runClock.model);

  return (
    <div className="composer-footer">
      <WorkspaceChips conversationId={props.conversationId} workspace={props.workspace} />
      {(harness !== null || model !== null) && (
        <span className="composer-agent">
          {harness && <span>{HARNESS_LABEL[harness]}</span>}
          {model && <span className="composer-model">{model}</span>}
        </span>
      )}
    </div>
  );
}
