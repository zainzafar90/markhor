import { useMemo, useState, type ReactElement } from "react";

import { CloseIcon } from "../art/icon.tsx";
import type { TodoItem } from "../contract/todo-contract.ts";
import { useActiveRunId } from "../transcript/transcript-hooks.ts";
import type { TranscriptStore } from "../transcript/transcript-store.ts";
import { useTodoDismissal } from "./todo-dismiss.ts";
import {
  MAX_SEGMENTS,
  todoLabel,
  todoRows,
  todoSignature,
  todoSummary,
  type OpenFolds,
} from "./todo-model.ts";
import { TodoRows, TodoSegments } from "./todo-rows.tsx";
import { useTodoList } from "./use-todo-list.ts";
import "../styles/todo-panel.css";

const CLOSED: OpenFolds = { earlier: false, later: false };

function narrowScreen(): boolean {
  return globalThis.matchMedia?.("(max-width: 640px)").matches ?? false;
}

/* the agent's own list, docked above the composer */
export function TodoPanel(props: {
  conversationId: string;
  store: TranscriptStore;
}): ReactElement | null {
  const items = useTodoList(props.conversationId);
  const live = useActiveRunId(props.store) !== null;
  const signature = useMemo(() => todoSignature(items), [items]);
  const [dismissed, dismiss] = useTodoDismissal(props.conversationId, signature);

  if (items.length === 0 || dismissed) {
    return null;
  }

  return <ShownPanel items={items} live={live} onDismiss={dismiss} />;
}

function ShownPanel(props: {
  items: readonly TodoItem[];
  live: boolean;
  onDismiss(): void;
}): ReactElement {
  const { items, live } = props;
  const summary = useMemo(() => todoSummary(items), [items]);
  const settled = summary.finished && !live;
  const [expanded, setExpanded] = useState(() => !summary.finished && !narrowScreen());
  const [open, setOpen] = useState<OpenFolds>(CLOSED);
  const [wasSettled, setWasSettled] = useState(settled);
  const rows = useMemo(() => todoRows(items, summary, open), [items, summary, open]);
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
    >
      <div className="todo-head">
        <button
          type="button"
          className="todo-toggle"
          aria-expanded={expanded}
          aria-label={todoLabel(items, summary)}
          onClick={() => setExpanded(!expanded)}
        >
          <span className="todo-title">Tasks</span>
          <span className="todo-current">{current?.text ?? "All done"}</span>
          {items.length > 1 && items.length <= MAX_SEGMENTS && <TodoSegments items={items} />}
          <span className="todo-count tabular">
            {summary.done}/{summary.total}
          </span>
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
          <TodoRows rows={rows} onOpen={(side) => setOpen({ ...open, [side]: true })} />
        </div>
      )}
    </section>
  );
}
