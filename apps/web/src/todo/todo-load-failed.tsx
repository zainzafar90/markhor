import type { ReactElement } from "react";

export function TodoLoadFailed(props: { onRetry(): void }): ReactElement {
  return (
    <p role="alert" className="pane-load-failed">
      Couldn't load the plan.{" "}
      <button type="button" className="link-button" onClick={props.onRetry}>
        Retry
      </button>
    </p>
  );
}
