import type { ReactElement } from "react";

import { useNow } from "../conversations/use-now.ts";
import { StatusRing } from "../status/status-ring.tsx";
import { planElapsed, planRing } from "./plan-card-model.ts";
import type { TodoSummary } from "./todo-model.ts";

function Elapsed(props: { startedAt: number }): ReactElement {
  return (
    <span className="todo-elapsed tabular">{planElapsed(props.startedAt, useNow(1_000))}</span>
  );
}

export function PlanHead(props: {
  summary: TodoSummary;
  live: boolean;
  /* null: no run to time */
  startedAt: number | null;
}): ReactElement {
  const { summary, live, startedAt } = props;
  const ring = planRing(summary, live);

  return (
    <>
      <StatusRing status={ring.status} progress={ring.progress} decorative />
      <span className="todo-title">Plan</span>
      <span className="todo-count tabular">
        {summary.done} of {summary.total}
      </span>
      <span className="todo-spacer" />
      {live && startedAt !== null && <Elapsed startedAt={startedAt} />}
      <span className="tool-chevron" aria-hidden="true" />
    </>
  );
}
