import type { ReactElement } from "react";

import { FolderIcon, MachineIcon } from "../art/icon.tsx";
import { ServerIcon } from "../art/details-icons.tsx";
import type { WorktreeStatus } from "../contract/git/worktree-contract.ts";
import { sessionFor, useEnvironments } from "../environments/environments-context.tsx";
import type { EnvStatus } from "../environments/environment-status.ts";
import type { ChatWorkspace } from "../shell/chat-workspace.ts";
import type { GitBar } from "../git/use-git-status.ts";
import { CopyButton } from "./details-copy-button.tsx";
import { DetailsBranchRow } from "./details-branch-row.tsx";
import { DetailsRow } from "./details-row.tsx";
import { DetailsSection } from "./details-section.tsx";
import { folderName, machineState, parentPath, showsBranchRow } from "./environment-rows-model.ts";

function branchLabel(branch: string | null, bar: GitBar): string {
  if (branch !== null) {
    return branch;
  }

  if (bar.status?.detached) {
    return "Detached HEAD";
  }

  return bar.loading ? "Reading git…" : "No branch";
}

function FolderRow(props: {
  folder: string | null;
  name: string | null;
  home: string | undefined;
}): ReactElement {
  const { folder } = props;

  if (folder === null) {
    return (
      <DetailsRow
        icon={<FolderIcon size={16} />}
        label="Scratch folder"
        detail="outside any project"
      />
    );
  }

  const path = parentPath(folder, props.home);
  const cut = path.lastIndexOf("/");

  return (
    <DetailsRow
      icon={<FolderIcon size={16} />}
      label={props.name ?? folderName(folder)}
      detail={path.slice(0, cut)}
      tail={path.slice(cut)}
      action={<CopyButton text={folder} label="Copy folder path" />}
    />
  );
}

export function DetailsEnvironment(props: {
  conversationId: string;
  workspace: ChatWorkspace;
  status: EnvStatus;
  worktree: WorktreeStatus | null;
  branch: string | null;
  bar: GitBar;
  inProject: boolean;
}): ReactElement {
  const { workspace, worktree, branch, bar } = props;
  const environments = useEnvironments();
  const session = sessionFor(environments, workspace.envKey);
  const remote = session?.environment.current === false;
  const home = session?.sync.snapshot().environment?.home_dir;
  const state = machineState(props.status);
  const folder = worktree?.kind === "folder" ? worktree.path : (workspace.project?.path ?? null);
  const showBranch = showsBranchRow({
    branch,
    inProject: props.inProject,
    detached: bar.status?.detached === true,
    loading: bar.loading,
  });

  return (
    <DetailsSection title="Environment">
      <DetailsRow
        icon={remote ? <ServerIcon size={16} /> : <MachineIcon size={16} />}
        label={workspace.envLabel}
        action={state && <span className="details-faint">{state}</span>}
      />
      <FolderRow folder={folder} name={workspace.project?.name ?? null} home={home} />
      {showBranch && (
        <DetailsBranchRow
          conversationId={props.conversationId}
          worktree={worktree}
          label={branchLabel(branch, bar)}
          inProject={props.inProject}
        />
      )}
    </DetailsSection>
  );
}
