import { useEffect, type ReactElement } from "react";

import type { MarkhorApi } from "../../api/markhor-api.ts";
import type { AppSession } from "../../app/app-session.ts";
import type { CleanupRequest } from "../../contract/git/worktree-cleanup-contract.ts";
import { ModalDialog } from "../../shell/modal-dialog.tsx";
import { CLEANUP_REASON_LABEL, planCleanup, type CleanupPlan } from "./worktree-cleanup-groups.ts";
import { useWorktreeAction } from "../actions/use-worktree-action.ts";
import { keptBecause } from "../worktree-labels.ts";
import { formatBytes } from "../worktree-size.ts";
import "./worktree-cleanup.css";

const cleanup = (api: MarkhorApi, body: CleanupRequest) => api.cleanupWorktrees(body);

function PlanList(props: { plan: CleanupPlan; done: boolean }): ReactElement {
  const { plan } = props;

  return (
    <>
      {plan.groups.map((group) => (
        <section key={group.reason} className="cleanup-group">
          <h3 className="label">
            {CLEANUP_REASON_LABEL[group.reason]} · {group.rows.length}
          </h3>
          <ul className="cleanup-rows">
            {group.rows.map((row) => (
              <li key={row.worktree_id}>
                <span className="cleanup-branch">{row.branch}</span>
                <span className="cleanup-size">
                  {row.size_bytes === null ? "size unknown" : formatBytes(row.size_bytes)}
                </span>
                <span className="cleanup-path">{row.path}</span>
              </li>
            ))}
          </ul>
        </section>
      ))}
      {plan.kept.length > 0 && (
        <section className="cleanup-group">
          <h3 className="label">Kept · {plan.kept.length}</h3>
          <ul className="cleanup-rows">
            {plan.kept.map((row) => (
              <li key={row.worktree_id}>
                <span className="cleanup-branch">{row.branch}</span>
                <span className="cleanup-path">{keptBecause(row.reasons)}</span>
              </li>
            ))}
          </ul>
        </section>
      )}
      {plan.skipped.length > 0 && (
        <section className="cleanup-group">
          <h3 className="label">Skipped · {plan.skipped.length}</h3>
          <ul className="cleanup-rows">
            {plan.skipped.map((row) => (
              <li key={row.worktree_id}>
                <span className="cleanup-branch">{row.worktree_id}</span>
                <span className="cleanup-path">{row.reason}</span>
              </li>
            ))}
          </ul>
        </section>
      )}
      {plan.count === 0 && (
        <p className="modal-text">
          {props.done ? "Nothing was removed." : "Nothing qualifies for cleanup right now."}
        </p>
      )}
    </>
  );
}

function summary(plan: CleanupPlan, done: boolean): string {
  const size = plan.bytes === null ? "" : ` and free about ${formatBytes(plan.bytes)}`;
  const count = `${plan.count} worktree${plan.count === 1 ? "" : "s"}`;

  return done ? `Removed ${count}${size}.` : `This will remove ${count}${size}.`;
}

/* a dry run first; nothing goes until it is confirmed */
export function CleanupDialog(props: {
  session: AppSession;
  projectId: string | null;
  onClose(): void;
}): ReactElement {
  const dry = useWorktreeAction(props.session, cleanup, undefined, false);
  const real = useWorktreeAction(props.session, cleanup, undefined, (report) => ({
    cleanup: report,
  }));
  const scope = props.projectId === null ? {} : { project_id: props.projectId };
  const { run: runDry } = dry;
  const shown = real.state.kind === "done" ? real.state : dry.state;
  const plan = shown.kind === "done" ? planCleanup(shown.value) : null;
  const finished = real.state.kind === "done";
  const busy = dry.state.kind === "busy" || real.state.kind === "busy";

  useEffect(() => {
    runDry({ dry_run: true, ...(props.projectId === null ? {} : { project_id: props.projectId }) });
  }, [runDry, props.projectId]);

  return (
    <ModalDialog title="Clean up worktrees" onClose={props.onClose} wide>
      {dry.state.kind === "busy" && <p className="modal-text">Checking what could go…</p>}
      {plan && !finished && plan.count > 0 && (
        <p className="modal-text">Dry run. {summary(plan, false)}</p>
      )}
      {plan && finished && <p className="modal-text">{summary(plan, true)}</p>}
      {plan && <PlanList plan={plan} done={finished} />}
      {[dry.state, real.state].map(
        (state) =>
          state.kind === "failed" && (
            <p key={state.message} className="form-error" role="alert">
              {state.message}
            </p>
          ),
      )}
      <div className="modal-actions">
        <button type="button" className="button quiet" onClick={props.onClose}>
          {finished ? "Close" : "Cancel"}
        </button>
        {!finished && (
          <button
            type="button"
            className="button primary"
            disabled={busy || plan === null || plan.count === 0}
            onClick={() => plan !== null && real.run({ dry_run: false, ids: plan.ids, ...scope })}
          >
            {real.state.kind === "busy" ? "Removing…" : `Remove ${plan?.count ?? 0}`}
          </button>
        )}
      </div>
    </ModalDialog>
  );
}
