import type { ReactElement } from "react";

import { StatusRing } from "../status/status-ring.tsx";
import { todoSummary } from "../todo/todo-model.ts";
import { TodoLoadFailed } from "../todo/todo-load-failed.tsx";
import { useTodoLoad } from "../todo/use-todo-list.ts";
import { todoRingStatus } from "./details-model.ts";
import { DetailsRow } from "./details-row.tsx";
import { DetailsSection } from "./details-section.tsx";

export function DetailsTodos(props: { conversationId: string }): ReactElement | null {
  const { items, failed, retry } = useTodoLoad(props.conversationId);
  const summary = todoSummary(items);

  if (failed) {
    return <TodoLoadFailed onRetry={retry} />;
  }

  if (items.length === 0) {
    return null;
  }

  return (
    <DetailsSection title="To-dos" aside={`${summary.done} of ${summary.total}`}>
      <ol className="details-list">
        {items.map((item, index) => (
          <li key={item.id ?? index}>
            <DetailsRow
              status={item.status}
              icon={<StatusRing status={todoRingStatus(item.status)} decorative />}
              label={item.text}
            />
          </li>
        ))}
      </ol>
    </DetailsSection>
  );
}
