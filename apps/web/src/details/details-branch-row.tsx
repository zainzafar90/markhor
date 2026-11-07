import type { ReactElement } from "react";

import { BranchIcon } from "../art/icon.tsx";
import { useAppSession } from "../app/app-context.tsx";
import type { MarkhorApi } from "../api/markhor-api.ts";
import type { WorktreeStatus } from "../contract/git/worktree-contract.ts";
import { WorktreeDialogs, useWorktreeDialog } from "../worktrees/actions/worktree-dialogs.tsx";
import { useWorktreeAction } from "../worktrees/actions/use-worktree-action.ts";
import { DetailsMenu } from "./details-menu.tsx";
import { DetailsRow } from "./details-row.tsx";
import { worktreeMenuItems } from "./worktree-menu-items.ts";

const rerun = (api: MarkhorApi, conversationId: string) => api.rerunWorktreeSetup(conversationId);

export function DetailsBranchRow(props: {
  conversationId: string;
  worktree: WorktreeStatus | null;
  label: string;
  inProject: boolean;
}): ReactElement {
  const session = useAppSession();
  const [dialog, setDialog] = useWorktreeDialog();
  const { worktree, conversationId } = props;
  const setup = useWorktreeAction(session, rerun, undefined, { conversationId });
  const inFolder = worktree?.kind === "folder";
  const hasActions = inFolder || props.inProject;

  return (
    <>
      <DetailsRow
        icon={<BranchIcon size={16} />}
        label={props.label}
        detail={inFolder ? "worktree" : undefined}
        action={
          hasActions && (
            <DetailsMenu
              label="Worktree actions"
              items={worktreeMenuItems(worktree, setDialog, {
                busy: setup.state.kind === "busy",
                run: () => setup.run(conversationId),
              })}
            />
          )
        }
      />
      {setup.state.kind === "failed" && (
        <p className="form-error" role="alert">
          {setup.state.message}
        </p>
      )}
      <WorktreeDialogs
        dialog={dialog}
        session={session}
        conversationId={conversationId}
        worktree={worktree}
        onClose={() => setDialog({ kind: "none" })}
      />
    </>
  );
}
