import { useQuery } from "@tanstack/react-query";
import type { ReactElement } from "react";

import type { MarkhorApi } from "../../api/markhor-api.ts";
import { useAppSession } from "../../app/app-context.tsx";
import type { SetupStep } from "../../contract/worktree-edit-contract.ts";
import { StatusRing } from "../../status/status-ring.tsx";
import { useCreateNotice } from "../new-chat/worktree-create-notices.ts";
import {
  STAGE_LABEL,
  setupFailed,
  setupRunning,
  setupSettled,
  setupSummary,
  stageRing,
} from "./worktree-setup-model.ts";
import { useWorktreeAction } from "../actions/use-worktree-action.ts";
import { setupQuery } from "../worktree-queries.ts";
import { setupVisible } from "./worktree-setup-view.ts";
import "./worktree-setup.css";

const cancel = (api: MarkhorApi, conversationId: string) => api.cancelWorktreeSetup(conversationId);

const rerun = (api: MarkhorApi, conversationId: string) => api.rerunWorktreeSetup(conversationId);

function StepLine(props: { step: SetupStep }): ReactElement {
  const { step } = props;

  return (
    <li className="wt-step" data-status={step.status}>
      <StatusRing status={stageRing(step.status)} />
      <span>{STAGE_LABEL[step.stage]}</span>
      <span className="wt-step-detail">{step.detail ?? step.status}</span>
    </li>
  );
}

/* stages with cancel and re-run; a failed setup never blocks the chat */
export function WorktreeSetupCard(props: { conversationId: string }): ReactElement | null {
  const session = useAppSession();
  const notice = useCreateNotice(props.conversationId);
  const query = useQuery(setupQuery(session, props.conversationId));
  const refresh = { conversationId: props.conversationId };
  const stop = useWorktreeAction(session, cancel, undefined, refresh);
  const again = useWorktreeAction(session, rerun, undefined, refresh);
  const steps = query.data?.steps ?? [];
  const running = setupRunning(steps);
  const quiet = steps.length > 0 && setupSettled(steps) && !setupFailed(steps);
  const failure = [stop.state, again.state].find((state) => state.kind === "failed");

  if (!setupVisible(steps, notice, query.error)) {
    return null;
  }

  return (
    <section
      className="wt-setup"
      aria-label="Worktree setup"
      data-quiet={quiet ? "true" : undefined}
    >
      {notice !== null && (
        <p className="wt-notice" role="status">
          {notice}
        </p>
      )}
      {query.isError && (
        <div role="alert">
          <p className="form-error">Couldn't read setup status: {query.error.message}</p>
          <button
            type="button"
            className="button small quiet"
            disabled={query.isFetching}
            onClick={() => void query.refetch()}
          >
            Retry
          </button>
        </div>
      )}
      {quiet ? (
        <p className="wt-setup-line">{setupSummary(steps)}</p>
      ) : (
        <ul className="wt-steps">
          {steps.map((step) => (
            <StepLine key={step.stage} step={step} />
          ))}
        </ul>
      )}
      {failure?.kind === "failed" && (
        <p className="form-error" role="alert">
          {failure.message}
        </p>
      )}
      {steps.length > 0 && (
        <div className="wt-setup-actions">
          {running ? (
            <button
              type="button"
              className="button small quiet"
              disabled={stop.state.kind === "busy"}
              onClick={() => stop.run(props.conversationId)}
            >
              Cancel
            </button>
          ) : (
            <button
              type="button"
              className="button small quiet"
              disabled={again.state.kind === "busy"}
              onClick={() => again.run(props.conversationId)}
            >
              Re-run setup
            </button>
          )}
        </div>
      )}
    </section>
  );
}
