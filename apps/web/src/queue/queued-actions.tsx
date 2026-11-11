import type { ReactElement } from "react";
import { ArrowIcon } from "../art/arrow-icons.tsx";

/* null: that move is not possible */
export function QueuedActions(props: {
  busy: boolean;
  onEdit(): void;
  onUp: (() => void) | null;
  onDown: (() => void) | null;
  onRemove(): void;
}): ReactElement {
  return (
    <>
      <button
        type="button"
        className="message-row-button"
        disabled={props.busy}
        onClick={props.onEdit}
      >
        Edit
      </button>
      <button
        type="button"
        className="message-row-button"
        aria-label="Move up"
        disabled={props.busy || props.onUp === null}
        onClick={() => props.onUp?.()}
      >
        <ArrowIcon to="up" />
      </button>
      <button
        type="button"
        className="message-row-button"
        aria-label="Move down"
        disabled={props.busy || props.onDown === null}
        onClick={() => props.onDown?.()}
      >
        <ArrowIcon to="down" />
      </button>
      <button
        type="button"
        className="message-row-button"
        disabled={props.busy}
        onClick={props.onRemove}
      >
        Remove
      </button>
    </>
  );
}
