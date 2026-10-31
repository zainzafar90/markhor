import type { ReactElement, ReactNode } from "react";

import { ExternalIcon } from "../art/arrow-icons.tsx";
import { useAppSession } from "../app/app-context.tsx";
import type { GitStatusReply } from "../contract/git/git-status-contract.ts";
import type { WorktreeStatus } from "../contract/git/worktree-contract.ts";
import type { MarkhorApi } from "../api/markhor-api.ts";
import { CopyButton } from "./details-copy-button.tsx";
import {
  WorktreeDialogs,
  useWorktreeDialog,
  type WorktreeDialog,
} from "../worktrees/actions/worktree-dialogs.tsx";
import {
  OPEN_FOLDER_UNAVAILABLE,
  canOpenFolder,
  openFolder,
} from "../worktrees/actions/worktree-folder.ts";
import { useWorktreeAction } from "../worktrees/actions/use-worktree-action.ts";
import { aheadBehind } from "../worktrees/worktree-labels.ts";
import { sizeLabel } from "../worktrees/worktree-size.ts";
import "./details-worktree.css";
import type { MenuItem } from "../ui/menu.tsx";
import { DetailsMenu } from "./details-menu.tsx";
import { DetailsSection } from "./details-section.tsx";

function Row(props: { label: string; children: ReactNode }): ReactElement {
  return (
    <div className="wt-row">
      <dt>{props.label}</dt>
      <dd>{props.children}</dd>
    </div>
  );
}

function WorktreeRows(props: {
  worktree: WorktreeStatus;
  status: GitStatusReply | null;
}): ReactElement {
  const { worktree, status } = props;
  const dirty = worktree.uncommitted ?? status?.uncommitted ?? null;

  return (
    <dl className="wt-rows">
      <Row label="Branch">
        <span className="wt-value">{worktree.branch}</span>
        <CopyButton text={worktree.branch} label="Copy branch name" />
      </Row>
      <Row label="Base">
        <span className="wt-value">{worktree.base_branch}</span>
      </Row>
      <Row label="Ahead / behind">{aheadBehind(status?.ahead ?? null, status?.behind ?? null)}</Row>
      <Row label="Uncommitted">{dirty === null ? "unknown" : `${dirty} files`}</Row>
      <Row label="PR">
        {worktree.pr_url ? (
          <a href={worktree.pr_url} target="_blank" rel="noreferrer">
            #{worktree.pr_number ?? "?"} <ExternalIcon />
          </a>
        ) : (
          "none yet"
        )}
      </Row>
      <Row label="Size">{sizeLabel(worktree)}</Row>
      <Row label="Path">
        <span className="wt-value wt-path" title={worktree.path}>
          {worktree.path}
        </span>
        <CopyButton text={worktree.path} label="Copy worktree path" />
      </Row>
    </dl>
  );
}

const rerun = (api: MarkhorApi, conversationId: string) => api.rerunWorktreeSetup(conversationId);

function menuItems(
  worktree: WorktreeStatus | null,
  setDialog: (dialog: WorktreeDialog) => void,
  setup: { busy: boolean; run(): void },
): MenuItem[] {
  if (worktree?.kind !== "folder") {
    return [
      {
        id: "move",
        label: "Move to a new worktree",
        run: () => setDialog({ kind: "move", direction: "worktree" }),
      },
    ];
  }

  const openable = canOpenFolder();

  return [
    {
      id: "open",
      label: "Open folder",
      hint: openable ? undefined : OPEN_FOLDER_UNAVAILABLE,
      disabled: !openable,
      run: () => openFolder(worktree.path),
    },
    { id: "setup", label: "Re-run setup", disabled: setup.busy, run: setup.run },
    {
      id: "rename",
      label: "Rename branch",
      hint: worktree.pr_number === null ? undefined : "A PR exists, so the name is fixed.",
      disabled: worktree.pr_number !== null,
      run: () => setDialog({ kind: "rename" }),
    },
    {
      id: "move",
      label: "Move to local",
      run: () => setDialog({ kind: "move", direction: "local" }),
    },
    { id: "remove", label: "Remove", danger: true, run: () => setDialog({ kind: "remove" }) },
  ];
}

/* in a worktree: facts and actions; in the checkout: one way out */
export function DetailsWorktree(props: {
  conversationId: string;
  worktree: WorktreeStatus | null;
  status: GitStatusReply | null;
  inProject: boolean;
}): ReactElement | null {
  const session = useAppSession();
  const [dialog, setDialog] = useWorktreeDialog();
  const { worktree } = props;
  const setup = useWorktreeAction(session, rerun, undefined, {
    conversationId: props.conversationId,
  });
  const inFolder = worktree?.kind === "folder";

  if (!inFolder && !props.inProject) {
    return null;
  }

  return (
    <DetailsSection
      title="Worktree"
      aside={
        <>
          {inFolder ? worktree.state : "local checkout"}
          <DetailsMenu
            label="Worktree actions"
            items={menuItems(worktree, setDialog, {
              busy: setup.state.kind === "busy",
              run: () => setup.run(props.conversationId),
            })}
          />
        </>
      }
    >
      {inFolder && <WorktreeRows worktree={worktree} status={props.status} />}
      {setup.state.kind === "failed" && (
        <p className="form-error" role="alert">
          {setup.state.message}
        </p>
      )}
      <WorktreeDialogs
        dialog={dialog}
        session={session}
        conversationId={props.conversationId}
        worktree={worktree}
        onClose={() => setDialog({ kind: "none" })}
      />
    </DetailsSection>
  );
}
