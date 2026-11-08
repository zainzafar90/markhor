/* ported from T3 Code (MIT): apps/server/src/orchestration-v2/Adapters/CodexAdapterV2.ts */
import { useMemo, useState, type ReactElement } from "react";

import { CloseIcon } from "../art/icon.tsx";
import { useOfflineReason } from "../connection/use-offline-reason.ts";
import type { TodoItem } from "../contract/run/todo-contract.ts";
import { useDrawerScope } from "../shell/use-shell-width.ts";
import { useActiveRunId, useChatPageSettled } from "../transcript/view/transcript-hooks.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { useTodoDismissal } from "./todo-dismiss.ts";
import {
  DESKTOP_FOLD_ABOVE,
  MAX_SEGMENTS,
  staleLabel,
  todoLabel,
  todoRows,
  todoSignature,
  todoSummary,
  type OpenFolds,
} from "./todo-model.ts";
import { PlanHead } from "./todo-plan-head.tsx";
import { TodoRows, TodoSegments } from "./todo-rows.tsx";
import { TodoLoadFailed } from "./todo-load-failed.tsx";
import { useTodoLoad } from "./use-todo-list.ts";
import "../styles/todo-panel.css";
import "../styles/desktop-plan.css";

const CLOSED: OpenFolds = { earlier: false, later: false };

function narrowScreen(): boolean {
  return globalThis.matchMedia?.("(max-width: 640px)").matches ?? false;
}

/* the agent's own list, docked above the composer */
export function TodoPanel(props: {
  conversationId: string;
  store: TranscriptStore;
}): ReactElement | null {
  const { items, explanation, failed, retry } = useTodoLoad(
    props.conversationId,
    useChatPageSettled(props.store),
  );
  const runId = useActiveRunId(props.store);
  const signature = useMemo(() => todoSignature(items), [items]);
  const [dismissed, dismiss] = useTodoDismissal(props.conversationId, signature);
  const desktop = useDrawerScope() === null;
  const offline = useOfflineReason();

  if (failed) {
    return <TodoLoadFailed onRetry={retry} />;
  }

  if (items.length === 0 || dismissed) {
    return null;
  }

  const startedAt = runId === null ? null : (props.store.runClock.timing(runId)?.startedAt ?? null);

  return (
    <ShownPanel
      items={items}
      explanation={explanation}
      live={runId !== null}
      startedAt={startedAt}
      desktop={desktop}
      offline={offline}
      onDismiss={dismiss}
    />
  );
}

function ShownPanel(props: {
  items: readonly TodoItem[];
  explanation: string | null;
  live: boolean;
  startedAt: number | null;
  desktop: boolean;
  offline: string | null;
  onDismiss(): void;
}): ReactElement {
  const { items, live } = props;
  const summary = useMemo(() => todoSummary(items), [items]);
  const settled = summary.finished && !live;
  const [expanded, setExpanded] = useState(() => !summary.finished && !narrowScreen());
  const [open, setOpen] = useState<OpenFolds>(CLOSED);
  const [wasSettled, setWasSettled] = useState(settled);
  const rows = useMemo(
    () => todoRows(items, summary, open, props.desktop ? DESKTOP_FOLD_ABOVE : undefined),
    [items, summary, open, props.desktop],
  );
  const current = summary.current === null ? null : items[summary.current];

  /* a list that just finished folds once */
  if (settled !== wasSettled) {
    setWasSettled(settled);

    if (settled) {
      setExpanded(false);
    }
  }

  return (
    <section
      className="todo-panel"
      aria-label="Agent tasks"
      data-live={live ? "true" : undefined}
      data-finished={summary.finished ? "true" : undefined}
      data-stale={props.offline === null ? undefined : "true"}
    >
      <div className="todo-head">
        <button
          type="button"
          className="todo-toggle"
          aria-expanded={expanded}
          aria-label={staleLabel(todoLabel(items, summary), props.offline)}
          onClick={() => setExpanded(!expanded)}
        >
          {props.desktop ? (
            <PlanHead summary={summary} live={live} startedAt={props.startedAt} />
          ) : (
            <>
              <span className="todo-title">Tasks</span>
              <span className="todo-current">{current?.text ?? "All done"}</span>
              {items.length > 1 && items.length <= MAX_SEGMENTS && <TodoSegments items={items} />}
              <span className="todo-count tabular">
                {summary.done}/{summary.total}
              </span>
            </>
          )}
        </button>
        <button
          type="button"
          className="icon-button small todo-dismiss"
          aria-label="Hide tasks"
          onClick={props.onDismiss}
        >
          <CloseIcon size={14} />
        </button>
      </div>
      {expanded && (
        <div className="todo-body">
          {props.explanation !== null && <p className="todo-note">{props.explanation}</p>}
          <TodoRows
            rows={rows}
            rings={props.desktop}
            onOpen={(side) => setOpen({ ...open, [side]: true })}
          />
        </div>
      )}
    </section>
  );
}
