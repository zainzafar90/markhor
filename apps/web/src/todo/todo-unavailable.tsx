import type { ReactElement } from "react";

export function TodoUnavailable(): ReactElement {
  return (
    <span className="todo-unavailable" title="Couldn't load the plan">
      Plan unavailable
    </span>
  );
}
