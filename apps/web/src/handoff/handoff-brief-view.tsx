import { useQuery } from "@tanstack/react-query";
import type { ReactElement } from "react";

import { describeFailure } from "../api/markhor-api.ts";
import { useAppSession } from "../app/app-context.tsx";
import { ModalDialog } from "../shell/modal-dialog.tsx";
import "../styles/handoff.css";

export type BriefSource = { kind: "text"; text: string } | { kind: "blob"; blobId: string };

const NOT_CARRIED =
  "Not carried over: attachments and images, thinking, tool output and approvals. Files are shared because the folder is shared.";

function BriefText(props: { text: string }): ReactElement {
  if (props.text === "") {
    return <p role="status">The brief is empty.</p>;
  }

  return (
    <pre className="handoff-brief-text" tabIndex={0} aria-label="Brief text">
      {props.text}
    </pre>
  );
}

function StoredBrief(props: { blobId: string }): ReactElement {
  const { api } = useAppSession();
  const blob = useQuery({
    queryKey: ["blob", props.blobId],
    staleTime: Infinity,
    queryFn: async () => {
      const result = await api.getBlob(props.blobId);

      if (result.kind !== "ok") {
        throw new Error(describeFailure(result));
      }

      return result.value;
    },
  });

  if (blob.isPending) {
    return <p role="status">Loading the brief…</p>;
  }

  if (blob.isError) {
    return (
      <p role="alert">
        The brief failed to load: {blob.error.message}{" "}
        <button type="button" className="link-button" onClick={() => void blob.refetch()}>
          Try again
        </button>
      </p>
    );
  }

  return <BriefText text={blob.data} />;
}

export function HandoffBriefView(props: {
  source: BriefSource;
  omitted?: number;
  onClose(): void;
}): ReactElement {
  const { source, omitted = 0 } = props;

  return (
    <ModalDialog title="Brief for the new agent" onClose={props.onClose} wide>
      <div className="handoff-brief">
        {source.kind === "text" ? (
          <BriefText text={source.text} />
        ) : (
          <StoredBrief blobId={source.blobId} />
        )}
        {omitted > 0 && (
          <p className="handoff-brief-note">
            {omitted === 1 ? "1 turn" : `${omitted} turns`} in the middle left out to fit.
          </p>
        )}
        <p className="handoff-brief-note">{NOT_CARRIED}</p>
      </div>
    </ModalDialog>
  );
}
