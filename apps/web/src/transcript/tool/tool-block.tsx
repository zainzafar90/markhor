import { useQuery } from "@tanstack/react-query";
import { useMemo, useState, type ReactElement } from "react";

import type { Block } from "../../contract/run/block-contract.ts";
import { useAppSession } from "../../app/app-context.tsx";
import { withoutSecrets } from "../../errors/error-secrets.ts";
import { LinkedText } from "../../file-links/linked-text.tsx";
import { useFindStepsOnto } from "../../find/find-context.ts";
import { blobQuery } from "../store/blob-queries.ts";
import { toolRowTitle } from "./tool-row-title.ts";
import { maskToolBody } from "./tool-secret-mask.ts";
import { useToolFindExpansion } from "./use-tool-find-expansion.ts";

type ToolBlockData = Extract<Block, { kind: "tool" }>;

function toolState(block: ToolBlockData): { label: string; tone: string } {
  if (block.is_error === null) {
    return { label: "Running", tone: "running" };
  }

  return block.is_error ? { label: "Error", tone: "error" } : { label: "Done", tone: "done" };
}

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

/* mounts only when open; masks once per preview */
function ToolBody(props: { block: ToolBlockData }): ReactElement {
  const { block } = props;
  const [full, setFull] = useState(false);
  const { input_preview, output_preview } = block;
  const { input, output } = useMemo(
    () => maskToolBody({ input_preview, output_preview }),
    [input_preview, output_preview],
  );

  return (
    <div className="tool-body">
      <p className="tool-label">Input</p>
      <pre className="tool-pre" data-find-text="">
        <LinkedText text={input} />
      </pre>
      {output !== null && (
        <>
          <p className="tool-label">Output</p>
          {full && block.blob_id ? (
            <FullOutput blobId={block.blob_id} />
          ) : (
            <pre className="tool-pre" data-find-text="">
              <LinkedText text={output} />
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
  );
}

export function ToolBlock(props: { block: ToolBlockData }): ReactElement {
  const { block } = props;
  const stepped = useFindStepsOnto(block.ordinal);
  const [open, toggleOpen] = useToolFindExpansion(stepped);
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
      {open && <ToolBody block={block} />}
    </div>
  );
}
