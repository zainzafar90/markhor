import type { ReactElement } from "react";

import type { TodoItem } from "../../contract/run/todo-contract.ts";

/* one segment per to-do; nothing when there is no plan */
export function DeckStepsBar(props: { items: readonly TodoItem[] }): ReactElement | null {
  if (props.items.length === 0) {
    return null;
  }

  return (
    <span className="deck-steps" aria-hidden="true">
      {props.items.map((item, index) => (
        <span
          key={index}
          className="deck-step"
          data-done={item.status === "completed" ? "true" : undefined}
        />
      ))}
    </span>
  );
}
