import type { ReactElement } from "react";

import type { DiffReply } from "../contract/git-contract.ts";
import { workspaceErrorCopy } from "../errors/workspace-error-copy.ts";
import { diffTotals } from "./diff-summary.ts";
import { PanelCard } from "./panel-card.tsx";
import { ShipBar } from "./ship-bar.tsx";
import type { DiffLoad } from "./use-diff.ts";
import type { GitBar } from "./use-git-status.ts";

export function DiffCounts(props: { diff: Pick<DiffReply, "files"> }): ReactElement {
  const totals = diffTotals(props.diff.files);

  return (
    <span className="diff-counts tabular">
      <span className="diff-add">+{totals.additions}</span>
      <span className="diff-del">−{totals.deletions}</span>
      <span className="muted">
        {totals.files} {totals.files === 1 ? "file" : "files"}
      </span>
    </span>
  );
}

export function ChangesCard(props: {
  conversationId: string;
  load: DiffLoad | undefined;
  loading: boolean;
  title: string;
  envLabel: string;
  online: boolean;
  bar: GitBar;
  /* worktree chats keep their branch */
  canSwitch: boolean;
  onOpenDiff(): void;
  onOpenPr(): void;
}): ReactElement {
  const { load } = props;

  if (load === undefined) {
    return (
      <PanelCard title="Changes">
        <p className="panel-muted">
          {props.loading ? "Reading git…" : "No git folder for this chat."}
        </p>
      </PanelCard>
    );
  }

  if (load.kind === "failed") {
    return (
      <PanelCard title="Changes">
        <p className="panel-muted" role="status">
          {workspaceErrorCopy(load.result, { envLabel: props.envLabel })}
        </p>
      </PanelCard>
    );
  }

  const { diff } = load;
  const empty = diff.files.length === 0;

  return (
    <PanelCard title="Changes" aside={empty ? null : <DiffCounts diff={diff} />}>
      {empty ? (
        <p className="panel-muted">No changes against {diff.base_branch} yet.</p>
      ) : (
        <button type="button" className="changed-files" onClick={props.onOpenDiff}>
          <span>
            {diff.files.length} changed {diff.files.length === 1 ? "file" : "files"}
          </span>
          <span className="muted">View diff →</span>
        </button>
      )}
      <ShipBar
        conversationId={props.conversationId}
        title={props.title}
        envLabel={props.envLabel}
        online={props.online}
        bar={props.bar}
        canSwitch={props.canSwitch}
        onOpenPr={props.onOpenPr}
      />
    </PanelCard>
  );
}
