import { useQuery } from "@tanstack/react-query";
import { useMemo, useState, type ReactElement } from "react";

import type { Block } from "../../contract/run/block-contract.ts";
import { useAppSession } from "../../app/app-context.tsx";
import { withoutSecrets } from "../../errors/error-secrets.ts";
import { LinkedText } from "../../file-links/linked-text.tsx";
import { blobQuery } from "../store/blob-queries.ts";

export type ToolBlockData = Extract<Block, { kind: "tool" }>;

function FullOutput(props: { blobId: string }): ReactElement {
  const session = useAppSession();
  const blob = useQuery(blobQuery(session, props.blobId));

  if (blob.isPending) {
    return <p className="tool-note">Loading full output…</p>;
  }

  if (blob.isError) {
    return (
      <p className="tool-note" role="alert">
        Full output failed to load: {blob.error.message}{" "}
        <button type="button" className="link-button" onClick={() => void blob.refetch()}>
          Try again
        </button>
      </p>
    );
  }

  return <MaskedFullOutput text={blob.data} />;
}

function MaskedFullOutput(props: { text: string }): ReactElement {
  const shown = useMemo(() => withoutSecrets(props.text), [props.text]);

  return (
    <pre className="tool-pre" data-find-text="">
      {shown}
    </pre>
  );
}

/* preview first, then load full output */
export function ToolOutput(props: { block: ToolBlockData; output: string }): ReactElement {
  const [full, setFull] = useState(false);
  const { blob_id } = props.block;

  return (
    <>
      {full && blob_id ? (
        <FullOutput blobId={blob_id} />
      ) : (
        <pre className="tool-pre" data-find-text="">
          <LinkedText text={props.output} />
        </pre>
      )}
      {blob_id && !full && (
        <button type="button" className="link-button" onClick={() => setFull(true)}>
          Load full output
        </button>
      )}
    </>
  );
}
