import { useMemo, type ReactElement } from "react";

import { useBlobUrl } from "../../../media/use-blob-url.ts";
import "../file-preview.css";

/* sandbox would disable the pdf viewer */
export function PdfView(props: { blob: Blob; name: string }): ReactElement {
  const typed = useMemo(() => new Blob([props.blob], { type: "application/pdf" }), [props.blob]);
  const url = useBlobUrl(typed);

  return url === null ? (
    <p className="modal-text">Loading…</p>
  ) : (
    /* oxlint-disable-next-line react/iframe-missing-sandbox */
    <iframe
      className="file-html-frame"
      title={`PDF ${props.name}`}
      src={url}
      referrerPolicy="no-referrer"
    />
  );
}
