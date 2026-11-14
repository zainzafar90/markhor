import { useEffect, useRef, useState, type ReactElement, type ReactNode } from "react";

import { failureMessage } from "../api/markhor-api.ts";
import { useAppSession } from "../app/app-context.tsx";
import type { AttachmentRef } from "../contract/workspace/attachment-contract.ts";
import { CloseIcon } from "../art/icon.tsx";
import "../styles/message-attachments.css";

type Full =
  | { kind: "loading" }
  | { kind: "ready"; url: string }
  | { kind: "failed"; message: string };

/* full size loads only when opened */
export function ImageViewerDialog(props: {
  image: AttachmentRef;
  /* bytes held here, not yet on the server */
  localUrl?: string | null;
  onClose(): void;
}): ReactElement {
  const session = useAppSession();
  const [full, setFull] = useState<Full>({ kind: "loading" });
  const id = props.image.attachment_id;
  const local = props.localUrl ?? null;

  useEffect(() => {
    if (local !== null) {
      return;
    }

    let url: string | null = null;
    let live = true;

    void session.api.attachmentBytes(id, "content").then((result) => {
      if (!live) {
        return;
      }

      if (result.kind !== "ok") {
        const gone = result.kind === "rejected" && result.status === 404;

        setFull({
          kind: "failed",
          message: gone
            ? "image (not available)"
            : failureMessage(result, session.reportUnauthorized),
        });
        return;
      }

      url = URL.createObjectURL(result.value);
      setFull({ kind: "ready", url });
    });

    return () => {
      live = false;

      if (url !== null) {
        URL.revokeObjectURL(url);
      }
    };
  }, [id, local, session]);

  return (
    <ViewerFrame name={props.image.name} onClose={props.onClose}>
      {local === null && full.kind === "loading" && <p className="image-viewer-note">Loading…</p>}
      {local === null && full.kind === "failed" && (
        <p className="image-viewer-note" role="alert">
          {full.message}
        </p>
      )}
      {(local !== null || full.kind === "ready") && (
        <img
          className="image-viewer-image"
          src={local ?? (full.kind === "ready" ? full.url : "")}
          alt={props.image.name}
          width={props.image.width ?? undefined}
          height={props.image.height ?? undefined}
        />
      )}
    </ViewerFrame>
  );
}

/* native dialog: focus trap, Escape, focus returns */
function ViewerFrame(props: { name: string; onClose(): void; children: ReactNode }): ReactElement {
  const dialog = useRef<HTMLDialogElement>(null);

  useEffect(() => {
    const element = dialog.current;
    const trigger = document.activeElement;

    element?.showModal();
    return () => {
      element?.close();

      if (trigger instanceof HTMLElement && trigger.isConnected) {
        trigger.focus({ preventScroll: true });
      }
    };
  }, []);

  return (
    <dialog
      ref={dialog}
      className="image-viewer"
      aria-label={props.name}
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
      <button
        type="button"
        className="image-viewer-close"
        aria-label="Close"
        onClick={props.onClose}
      >
        <CloseIcon size={16} />
      </button>
      <figure className="image-viewer-figure">
        {props.children}
        <figcaption className="image-viewer-caption">{props.name}</figcaption>
      </figure>
    </dialog>
  );
}
