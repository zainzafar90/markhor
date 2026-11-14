import { useEffect, useRef, useState, type ReactElement } from "react";

import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import { ModalDialog } from "../shell/modal-dialog.tsx";
import { usePanelWidth } from "../shell/use-shell-width.ts";
import { BackgroundTasksList } from "./background-tasks-list.tsx";
import { BackgroundTasksPopover } from "./background-tasks-popover.tsx";
import { backgroundOf, runningTasksLabel } from "./background-tasks-state.ts";
import "./background-tasks.css";

export function BackgroundTasksLine(props: {
  summary: ConversationSummary | null;
}): ReactElement | null {
  const button = useRef<HTMLButtonElement>(null);
  const [open, setOpen] = useState(false);
  const refocus = useRef(false);
  const phone = usePanelWidth() === "phone";
  const background = backgroundOf(props.summary);

  /* modal sheet keeps page inert until unmounted */
  useEffect(() => {
    if (!open && refocus.current) {
      refocus.current = false;
      button.current?.focus();
    }
  }, [open]);

  if (background.total === 0) {
    return null;
  }

  const label = runningTasksLabel(background.total);

  function close(returnFocus: boolean): void {
    refocus.current = returnFocus;
    setOpen(false);
  }

  return (
    <div className="background-line">
      <button
        ref={button}
        type="button"
        className="step-row"
        aria-haspopup="dialog"
        aria-expanded={open}
        aria-label={`${label}, show list`}
        /* press must not blur open popover */
        onMouseDown={(event) => open && event.preventDefault()}
        onClick={() => (open ? close(true) : setOpen(true))}
      >
        <span className="step-text">{label}</span>
      </button>
      {open && phone && (
        <ModalDialog title="Background tasks" onClose={() => close(true)}>
          <BackgroundTasksList background={background} />
        </ModalDialog>
      )}
      {open && !phone && (
        <BackgroundTasksPopover anchor={button} background={background} onClose={close} />
      )}
    </div>
  );
}
