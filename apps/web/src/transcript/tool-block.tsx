import { useQuery } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";

import type { Block } from "../contract/block-contract.ts";
import { describeFailure } from "../api/markhor-api.ts";
import { useAppSession } from "../app/app-context.tsx";
import { withoutSecrets } from "../errors/error-secrets.ts";
import { LinkedText } from "../file-links/linked-text.tsx";
import { useFindStepsOnto } from "../find/find-context.ts";
import { toolRowTitle } from "./tool-row-title.ts";
import { useToolFindExpansion } from "./use-tool-find-expansion.ts";

type ToolBlockData = Extract<Block, { kind: "tool" }>;

function toolState(block: ToolBlockData): { label: string; tone: string } {
  if (block.is_error === null) {
    return { label: "Running", tone: "running" };
  }

  return block.is_error ? { label: "Error", tone: "error" } : { label: "Done", tone: "done" };
}

function FullOutput(props: { blobId: string }): ReactElement {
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

  return (
    <pre className="tool-pre" data-find-text="">
      {blob.data}
    </pre>
  );
}

export function ToolBlock(props: { block: ToolBlockData }): ReactElement {
  const { block } = props;
  const stepped = useFindStepsOnto(block.ordinal);
  const [open, toggleOpen] = useToolFindExpansion(stepped);
  const [full, setFull] = useState(false);

  const state = toolState(block);

  return (
    <div className={`tool tool-${state.tone}`}>
      <button type="button" className="tool-head" aria-expanded={open} onClick={toggleOpen}>
        <span className="tool-chevron" aria-hidden="true" />
        <span className="tool-title">{toolRowTitle(block)}</span>
        {state.tone !== "done" && (
          <span className={`tool-state tool-state-${state.tone}`}>{state.label}</span>
        )}
      </button>
      {open && (
        <div className="tool-body">
          <p className="tool-label">Input</p>
          <pre className="tool-pre" data-find-text="">
            <LinkedText text={withoutSecrets(block.input_preview)} />
          </pre>
          {block.output_preview !== null && (
            <>
              <p className="tool-label">Output</p>
              {full && block.blob_id ? (
                <FullOutput blobId={block.blob_id} />
              ) : (
                <pre className="tool-pre" data-find-text="">
                  <LinkedText text={block.output_preview} />
                </pre>
              )}
            </>
          )}
          {block.blob_id && !full && (
            <button type="button" className="link-button" onClick={() => setFull(true)}>
              Load full output
            </button>
          )}
        </div>
      )}
    </div>
  );
}
