import { useQuery } from "@tanstack/react-query";
import { useSyncExternalStore, type ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { BranchIcon, FolderIcon } from "../art/icon.tsx";
import type { Harness } from "../contract/harness-contract.ts";
import { diffQuery } from "../git/use-diff.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import { ModelPicker } from "../models/model-picker.tsx";
import type { ChatModel } from "../models/use-chat-model.ts";
import type { ChatWorkspace } from "../shell/chat-workspace.ts";
import "../styles/composer-context.css";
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
      {multiEnv && <span className="composer-chip composer-chip-env">{envLabel}</span>}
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
      {worktree?.kind === "folder" && <span className="badge badge-blue">Worktree</span>}
    </span>
  );
}

/* chat null: the chat's model is not known yet */
export function ComposerContext(props: {
  store: TranscriptStore;
  conversationId: string;
  harness: Harness | null;
  workspace: ChatWorkspace;
  chat: ChatModel | null;
}): ReactElement | null {
  const { store, harness, chat } = props;
  const lastRun = useSyncExternalStore(store.blocks.subscribeAny, store.runClock.model);

  return (
    <div className="composer-context">
      <WorkspaceChips conversationId={props.conversationId} workspace={props.workspace} />
      {harness !== null && (
        <span className="composer-agent">
          <span>{HARNESS_LABEL[harness]}</span>
          {chat === null ? (
            lastRun && <span className="composer-model">{lastRun}</span>
          ) : (
            <ModelPicker harness={harness} chat={chat} lastRun={lastRun} />
          )}
        </span>
      )}
    </div>
  );
}
