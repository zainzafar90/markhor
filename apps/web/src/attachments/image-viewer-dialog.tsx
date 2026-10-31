import { useEffect, useState, type ReactElement } from "react";

import { failureMessage } from "../api/markhor-api.ts";
import { useAppSession } from "../app/app-context.tsx";
import type { AttachmentRef } from "../contract/workspace/attachment-contract.ts";
import { ModalDialog } from "../shell/modal-dialog.tsx";

type Full =
  | { kind: "loading" }
  | { kind: "ready"; url: string }
  | { kind: "failed"; message: string };

/* full size loads only when opened */
export function ImageViewerDialog(props: { image: AttachmentRef; onClose(): void }): ReactElement {
  const session = useAppSession();
  const [full, setFull] = useState<Full>({ kind: "loading" });
  const id = props.image.attachment_id;

  useEffect(() => {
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
  }, [id, session]);

  return (
    <ModalDialog title={props.image.name} onClose={props.onClose} wide>
      {full.kind === "loading" && <p className="modal-text">Loading…</p>}
      {full.kind === "failed" && (
        <p className="form-error" role="alert">
          {full.message}
        </p>
      )}
      {full.kind === "ready" && (
        <img
          className="image-viewer-image"
          src={full.url}
          alt={props.image.name}
          width={props.image.width ?? undefined}
          height={props.image.height ?? undefined}
        />
      )}
    </ModalDialog>
  );
}
