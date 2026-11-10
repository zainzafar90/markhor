import { useEffect, useState, type ReactElement } from "react";

import { formatBytes } from "../../../attachments/attachment-limits.ts";
import type { OfficeText } from "./office-extract.ts";
import type { OfficeKind } from "./office-kind.ts";
import { OfficeBody } from "./preview-office-parts.tsx";
import "../file-preview.css";

type State = { text: OfficeText } | { failure: string } | null;

function describe(error: unknown): string {
  return error instanceof Error && error.name !== "TypeError" && error.message !== ""
    ? error.message
    : "This file could not be read.";
}

/* zip code loads only when a preview opens */
async function load(blob: Blob, kind: OfficeKind): Promise<State> {
  try {
    const { extractOffice } = await import("./office-extract.ts");
    const { OFFICE_LIMITS } = await import("./office-zip.ts");

    if (blob.size > OFFICE_LIMITS.fileBytes) {
      return {
        failure: `This file is ${formatBytes(blob.size)}; previews stop at ${formatBytes(OFFICE_LIMITS.fileBytes)}.`,
      };
    }

    return { text: extractOffice(kind, new Uint8Array(await blob.arrayBuffer())) };
  } catch (error) {
    return { failure: describe(error) };
  }
}

export function OfficeView(props: { blob: Blob; kind: OfficeKind }): ReactElement {
  const [state, setState] = useState<State>(null);

  useEffect(() => {
    let live = true;

    void load(props.blob, props.kind).then((next) => live && setState(next));

    return () => {
      live = false;
    };
  }, [props.blob, props.kind]);

  if (state === null) {
    return <p className="modal-text">Reading…</p>;
  }

  if ("failure" in state) {
    return (
      <p className="form-error" role="alert">
        {`Cannot preview this file: ${state.failure} Use Open in editor to view it elsewhere.`}
      </p>
    );
  }

  return (
    <>
      <p className="panel-muted file-viewer-note">Text only; layout and images are not shown.</p>
      <OfficeBody text={state.text} />
    </>
  );
}
