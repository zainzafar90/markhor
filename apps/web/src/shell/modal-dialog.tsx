import { useEffect, useId, useRef, type ReactElement, type ReactNode } from "react";

import { CloseIcon } from "../art/icon.tsx";

/* the first field, or quietly the dialog: never the close button */
function focusFirst(dialog: HTMLDialogElement | null): void {
  const field = dialog?.querySelector<HTMLElement>("input:not([type='checkbox']), textarea");

  (field ?? dialog)?.focus({ preventScroll: true });
}

/* native dialog: focus trap, Escape and inert page */
export function ModalDialog(props: {
  title: string;
  onClose(): void;
  children: ReactNode;
  wide?: boolean;
}): ReactElement {
  const dialog = useRef<HTMLDialogElement>(null);
  const titleId = useId();

  useEffect(() => {
    const element = dialog.current;

    element?.showModal();
    focusFirst(element);
    return () => element?.close();
  }, []);

  return (
    <dialog
      ref={dialog}
      className={props.wide ? "modal modal-wide" : "modal"}
      aria-labelledby={titleId}
      tabIndex={-1}
      onCancel={(event) => {
        event.preventDefault();
        props.onClose();
      }}
      onClick={(event) => {
        if (event.target === event.currentTarget) {
          props.onClose();
        }
      }}
    >
      <div className="modal-inner">
        <header className="modal-head">
          <h2 id={titleId}>{props.title}</h2>
          <button type="button" className="icon-button" aria-label="Close" onClick={props.onClose}>
            <CloseIcon size={16} />
          </button>
        </header>
        {props.children}
      </div>
    </dialog>
  );
}
