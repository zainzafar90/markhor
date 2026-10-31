import type { ReactElement } from "react";
import { ArrowIcon } from "../art/arrow-icons.tsx";

/* a queued row's buttons; null: that move is not possible */
export function QueuedActions(props: {
  busy: boolean;
  onEdit(): void;
  onUp: (() => void) | null;
  onDown: (() => void) | null;
  onRemove(): void;
}): ReactElement {
  return (
    <div className="message-actions">
      <button type="button" className="button small" disabled={props.busy} onClick={props.onEdit}>
        Edit
      </button>
      <button
        type="button"
        className="button small"
        aria-label="Move up"
        disabled={props.busy || props.onUp === null}
        onClick={() => props.onUp?.()}
      >
        <ArrowIcon to="up" />
      </button>
      <button
        type="button"
        className="button small"
        aria-label="Move down"
        disabled={props.busy || props.onDown === null}
        onClick={() => props.onDown?.()}
      >
        <ArrowIcon to="down" />
      </button>
      <button
        type="button"
        className="button small quiet"
        disabled={props.busy}
        onClick={props.onRemove}
      >
        Remove
      </button>
    </div>
  );
}
