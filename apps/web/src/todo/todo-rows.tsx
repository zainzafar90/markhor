import { memo, type ReactElement } from "react";

import type { TodoItem, TodoStatus } from "../contract/run/todo-contract.ts";
import { StatusRing } from "../status/status-ring.tsx";
import { stepRing } from "./plan-card-model.ts";
import type { FoldSide, TodoRow } from "./todo-model.ts";

const STATUS_WORD: Record<TodoStatus, string> = {
  pending: "to do",
  in_progress: "in progress",
  completed: "done",
};

/* agent text is plain text, never HTML */
const ItemRow = memo(function ItemRow(props: { item: TodoItem; rings: boolean }): ReactElement {
  const { status, text } = props.item;
  const ring = stepRing(status);

  return (
    <li className="todo-item" data-status={status}>
      {props.rings ? (
        <StatusRing status={ring.status} progress={ring.progress} decorative />
      ) : (
        <span className="todo-mark" aria-hidden="true" />
      )}
      <span className="todo-text">{text}</span>
      <span className="visually-hidden">, {STATUS_WORD[status]}</span>
    </li>
  );
});

export function TodoRows(props: {
  rows: TodoRow[];
  /* desktop: status rings in place of dots */
  rings: boolean;
  onOpen(side: FoldSide): void;
}): ReactElement {
  return (
    <ol className="todo-list">
      {props.rows.map((row) =>
        row.kind === "item" ? (
          <ItemRow key={`item-${row.index}`} item={row.item} rings={props.rings} />
        ) : (
          <li key={`fold-${row.side}`} className="todo-fold-row">
            <button type="button" className="todo-fold" onClick={() => props.onOpen(row.side)}>
              {row.count} {row.side}
            </button>
          </li>
        ),
      )}
    </ol>
  );
}

export function TodoSegments(props: { items: readonly TodoItem[] }): ReactElement {
  return (
    <span className="todo-segments" aria-hidden="true">
      {props.items.map((item, index) => (
        <span key={index} className="todo-segment" data-status={item.status} />
      ))}
    </span>
  );
}
