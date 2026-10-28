import type { ReactElement } from "react";

import { StatusRing } from "../status/status-ring.tsx";
import { todoSummary } from "../todo/todo-model.ts";
import { useTodoList } from "../todo/use-todo-list.ts";
import { todoRingStatus } from "./details-model.ts";
import { DetailsSection } from "./details-section.tsx";

export function DetailsTodos(props: { conversationId: string }): ReactElement | null {
  const items = useTodoList(props.conversationId);
  const summary = todoSummary(items);

  if (items.length === 0) {
    return null;
  }

  return (
    <DetailsSection title="To-dos" aside={`${summary.done} of ${summary.total}`}>
      <ol className="details-list">
        {items.map((item, index) => (
          <li key={item.id ?? index} className="details-row" data-status={item.status}>
            <StatusRing status={todoRingStatus(item.status)} progress={0.5} />
            <span className="details-row-text">{item.text}</span>
          </li>
        ))}
      </ol>
    </DetailsSection>
  );
}
