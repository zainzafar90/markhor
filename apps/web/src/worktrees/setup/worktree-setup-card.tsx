import { useQuery } from "@tanstack/react-query";
import type { ReactElement } from "react";

import type { MarkhorApi } from "../../api/markhor-api.ts";
import { useAppSession } from "../../app/app-context.tsx";
import type { ScriptRun } from "../../contract/workspace/project-script-contract.ts";
import { ScriptRunOutput } from "../../scripts/script-run-output.tsx";
import { StatusRing } from "../../status/status-ring.tsx";
import { useCreateNotice } from "../new-chat/worktree-create-notices.ts";
import {
  copyFailureLine,
  setupLine,
  setupNeedsStrip,
  setupRunning,
  stageRing,
} from "./worktree-setup-model.ts";
import { useWorktreeAction } from "../actions/use-worktree-action.ts";
import { setupQuery } from "../worktree-queries.ts";
import { setupVisible } from "./worktree-setup-view.ts";
import "./worktree-setup.css";

const cancel = (api: MarkhorApi, conversationId: string) => api.cancelWorktreeSetup(conversationId);

const rerun = (api: MarkhorApi, conversationId: string) => api.rerunWorktreeSetup(conversationId);

/* one line while running or failed; gone once setup succeeded */
export function WorktreeSetupCard(props: {
  conversationId: string;
  failedRun: ScriptRun | null;
}): ReactElement | null {
  const session = useAppSession();
  const notice = useCreateNotice(props.conversationId);
  const query = useQuery(setupQuery(session, props.conversationId));
  const refresh = { conversationId: props.conversationId };
  const stop = useWorktreeAction(session, cancel, undefined, refresh);
  const again = useWorktreeAction(session, rerun, undefined, refresh);
  const steps = query.data?.steps ?? [];
  const running = setupRunning(steps);
  const failure = [stop.state, again.state].find((state) => state.kind === "failed");
  const strip = setupNeedsStrip(steps);
  const copyFailure = props.failedRun === null ? null : copyFailureLine(steps);
  const action = running ? stop : again;

  if (!setupVisible(steps, notice, query.error) || (!strip && !query.isError && !notice)) {
    return null;
  }

  return (
    <section className="wt-setup" aria-label="Worktree setup">
      {strip && props.failedRun === null && (
        <>
          <StatusRing status={stageRing(running ? "running" : "failed")} />
          <p className="wt-setup-line" role="status">
            {setupLine(steps)}
          </p>
        </>
      )}
      {strip && copyFailure !== null && (
        <p className="wt-setup-line" role="status">
          {copyFailure}
        </p>
      )}
      {strip && props.failedRun !== null && <ScriptRunOutput run={props.failedRun} open={false} />}
      {query.isError && (
        <p className="wt-setup-line" role="status">
          Setup status unavailable
        </p>
      )}
      {notice !== null && !strip && (
        <p className="wt-setup-line" role="status">
          {notice}
        </p>
      )}
      {failure?.kind === "failed" && (
        <p className="form-error wt-setup-line" role="alert">
          {failure.message}
        </p>
      )}
      <div className="wt-setup-actions">
        {query.isError && (
          <button
            type="button"
            className="button small quiet"
            disabled={query.isFetching}
            onClick={() => void query.refetch()}
          >
            Retry
          </button>
        )}
        {strip && (
          <button
            type="button"
            className="button small quiet"
            disabled={action.state.kind === "busy"}
            onClick={() => action.run(props.conversationId)}
          >
            {running ? "Cancel" : "Re-run setup"}
          </button>
        )}
      </div>
    </section>
  );
}
