import { use, useMemo, type ReactElement } from "react";

import { toolFactsOf } from "../../contract/run/tool-facts-contract.ts";
import { withoutSecrets } from "../../errors/error-secrets.ts";
import { useFindPattern } from "../../find/find-context.ts";
import { TurnDiffLinkContext } from "../../git/turn-diff-link.tsx";
import { ToolOutput, type ToolBlockData } from "./tool-detail-output.tsx";
import { ToolDetailPlain } from "./tool-detail-plain.tsx";
import { hiddenFindHit } from "./tool-find-hidden.ts";
import { RowCounts } from "./tool-row-counts.tsx";

function OpenDiff(props: { runId: string | null; path: string }): ReactElement | null {
  const open = use(TurnDiffLinkContext);
  const { runId } = props;

  if (open === null || runId === null) {
    return null;
  }

  return (
    <button type="button" className="link-button" onClick={() => open(runId, props.path)}>
      Open diff
    </button>
  );
}

function PathLine(props: { block: ToolBlockData; diff: boolean }): ReactElement | null {
  const facts = toolFactsOf(props.block);

  if (facts.target === null) {
    return null;
  }

  return (
    <p className="tool-path" data-find-text="">
      <code>{withoutSecrets(facts.target)}</code>
      <RowCounts added={facts.added} removed={facts.removed} />
      {props.diff && <OpenDiff runId={props.block.run_id} path={facts.target} />}
    </p>
  );
}

/* read and edit: path, then output */
export function ToolDetailFile(props: { block: ToolBlockData; edits: boolean }): ReactElement {
  const { block, edits } = props;
  const output = useMemo(
    () => (block.output_preview === null ? null : withoutSecrets(block.output_preview)),
    [block.output_preview],
  );
  /* successful edits print nothing useful */
  const showOutput = output !== null && output !== "" && (!edits || block.is_error === true);
  const pattern = useFindPattern();
  const drawn = `${toolFactsOf(block).target ?? ""}\n${showOutput ? output : ""}`;
  const plain = hiddenFindHit(block, drawn, pattern);

  return (
    <div className="tool-body">
      <PathLine block={block} diff={edits} />
      {showOutput && <ToolOutput block={block} output={output} />}
      {plain && <ToolDetailPlain block={block} />}
    </div>
  );
}
