import { useEffect, useRef, useState, type ReactElement } from "react";

import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import { ModalDialog } from "../shell/modal-dialog.tsx";
import { usePanelWidth } from "../shell/use-shell-width.ts";
import { BackgroundTasksList } from "./background-tasks-list.tsx";
import { BackgroundTasksPopover } from "./background-tasks-popover.tsx";
import { useNow } from "../conversations/use-now.ts";
import {
  backgroundLineLabel,
  backgroundOf,
  runningOf,
  wakeupAtOf,
  wakesInLabel,
} from "./background-tasks-state.ts";
import "./background-tasks.css";

export function BackgroundTasksLine(props: {
  summary: ConversationSummary | null;
}): ReactElement | null {
  const button = useRef<HTMLButtonElement>(null);
  const [open, setOpen] = useState(false);
  const refocus = useRef(false);
  const phone = usePanelWidth() === "phone";
  const background = backgroundOf(props.summary);
  const now = useNow();
  const due = wakeupAtOf(props.summary);
  const label = backgroundLineLabel(
    runningOf(background).total,
    due === null ? null : wakesInLabel(due, now),
  );

  /* modal sheet keeps page inert until unmounted */
  useEffect(() => {
    if (!open && refocus.current) {
      refocus.current = false;
      button.current?.focus();
    }
  }, [open]);

  if (label === null) {
    return null;
  }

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
          <BackgroundTasksList
            background={background}
            wakeup={due === null ? null : { due, now }}
          />
        </ModalDialog>
      )}
      {open && !phone && (
        <BackgroundTasksPopover
          anchor={button}
          background={background}
          wakeup={due === null ? null : { due, now }}
          onClose={close}
        />
      )}
    </div>
  );
}
