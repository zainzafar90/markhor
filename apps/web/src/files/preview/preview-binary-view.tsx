import type { ReactElement } from "react";

import { formatBytes } from "../../attachments/attachment-limits.ts";
import type { RootId } from "../../contract/workspace/folder-files-contract.ts";
import { FileImageView } from "../file-viewer-image.tsx";
import type { ViewerKind } from "../file-viewer-kind.ts";
import { AudioPreview } from "./preview-audio-view.tsx";
import { FontSpecimen } from "./preview-font-view.tsx";
import { officeKind } from "./office/office-kind.ts";
import { OfficeView } from "./office/preview-office-view.tsx";
import { PdfView } from "./office/preview-pdf-view.tsx";
import { usePreviewBlob } from "./use-preview-blob.ts";
import "./file-preview.css";

const FONT_LIMIT_BYTES = 8 * 1024 * 1024;

type Props = { kind: ViewerKind; conversationId: string; path: string; rootId: RootId };

function PreviewMessage(props: { text: string; alert: boolean }): ReactElement {
  return props.alert ? (
    <p className="form-error" role="alert">
      {props.text}
    </p>
  ) : (
    <div className="file-preview-stage">
      <p className="modal-text">{props.text}</p>
    </div>
  );
}

function BlobView(props: Props): ReactElement {
  const blob = usePreviewBlob(props.conversationId, props.path, props.rootId);

  if (blob.isPending) {
    return <PreviewMessage text="Loading…" alert={false} />;
  }

  if (blob.error) {
    return <PreviewMessage text={blob.error.message} alert />;
  }

  if (props.kind === "font" && blob.data.size > FONT_LIMIT_BYTES) {
    return (
      <PreviewMessage
        text={`This font is ${formatBytes(blob.data.size)}; previews stop at ${formatBytes(FONT_LIMIT_BYTES)}.`}
        alert
      />
    );
  }

  if (props.kind === "pdf") {
    return <PdfView blob={blob.data} name={props.path} />;
  }

  const office = props.kind === "office" ? officeKind(props.path) : null;

  if (office !== null) {
    return <OfficeView blob={blob.data} kind={office} />;
  }

  return <FontSpecimen blob={blob.data} />;
}

export function FileBinaryView(props: Props): ReactElement {
  if (props.kind === "image") {
    return (
      <FileImageView
        key={`${props.rootId ?? ""}:${props.path}`}
        conversationId={props.conversationId}
        path={props.path}
        rootId={props.rootId}
      />
    );
  }

  const key = `${props.rootId ?? ""}:${props.path}`;

  return props.kind === "audio" ? (
    <AudioPreview key={key} {...props} />
  ) : (
    <BlobView key={key} {...props} />
  );
}
