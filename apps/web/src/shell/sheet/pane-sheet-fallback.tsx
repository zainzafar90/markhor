import type { ReactElement } from "react";

import { RetryNotice, type FailureProps } from "../../ui/lazy/lazy-load-boundary.ts";
import type { RightPane as RightPaneType } from "../right-pane.tsx";
import { usePaneFocus } from "../use-pane-focus.ts";

type SheetProps = Parameters<typeof RightPaneType>[0];

/* same backdrop, Escape and focus as pane */
function PaneSheet(
  props: SheetProps & { onRetry: (() => void) | null; retries: number },
): ReactElement {
  const root = usePaneFocus(props.pane, props.conversationId, props.onClose, true);

  return (
    <div ref={root} className="right-pane" data-pane={props.pane} inert={props.inert}>
      <button
        type="button"
        className="sheet-backdrop"
        aria-label="Close panel"
        onClick={props.onClose}
      />
      {props.onRetry && <RetryNotice onRetry={props.onRetry} retries={props.retries} />}
    </div>
  );
}

export function PaneSheetFallback(props: SheetProps): ReactElement {
  return <PaneSheet {...props} onRetry={null} retries={0} />;
}

export function PaneSheetFailure(props: FailureProps<SheetProps>): ReactElement {
  return <PaneSheet {...props} />;
}
