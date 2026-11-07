import { use, useMemo, type ReactElement } from "react";

import { editPathsOf, toolFactsOf } from "../../contract/run/tool-facts-contract.ts";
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

function PathLine(props: {
  block: ToolBlockData;
  path: string;
  first: boolean;
  diff: boolean;
}): ReactElement {
  const { block, path } = props;
  const facts = toolFactsOf(block);

  return (
    <p className="tool-path" data-find-text="">
      <code>{withoutSecrets(path)}</code>
      {props.first && <RowCounts added={facts.added} removed={facts.removed} />}
      {props.diff && <OpenDiff runId={block.run_id} path={path} />}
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
  const paths = editPathsOf(toolFactsOf(block));
  const drawn = `${paths.join("\n")}\n${showOutput ? output : ""}`;
  const plain = hiddenFindHit(block, drawn, pattern);

  return (
    <div className="tool-body">
      {paths.map((path, index) => (
        <PathLine key={path} block={block} path={path} first={index === 0} diff={edits} />
      ))}
      {showOutput && <ToolOutput block={block} output={output} />}
      {plain && <ToolDetailPlain block={block} outputDrawn={showOutput} />}
    </div>
  );
}
