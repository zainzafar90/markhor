import type { ReactElement } from "react";

import { toolFactsOf } from "../../contract/run/tool-facts-contract.ts";
import { CloseIcon } from "../../art/icon.tsx";
import { useFindStepsOnto } from "../../find/find-context.ts";
import { SubagentProgress } from "../subagent/subagent-progress.tsx";
import { ToolDetail } from "./tool-detail.tsx";
import type { ToolBlockData } from "./tool-detail-output.tsx";
import { ToolElapsed } from "./tool-elapsed.tsx";
import { SubagentMark } from "../subagent/subagent-mark.tsx";
import { ToolKindIcon } from "./tool-kind-icon.tsx";
import { ToolLiveTail } from "./tool-live-tail.tsx";
import type { BackgroundTag } from "./background-tag.ts";
import { imagePathOf } from "./step-image.ts";
import { StepThumbs } from "./step-thumbs.tsx";
import { RowCounts } from "./tool-row-counts.tsx";
import { rowKind, rowLabelOf } from "./tool-row-label.ts";
import { useToolFindExpansion } from "./use-tool-find-expansion.ts";

function RowText(props: {
  block: ToolBlockData;
  live: boolean;
  tag: BackgroundTag | null;
}): ReactElement {
  const { block } = props;
  const label = rowLabelOf(block, props.live);
  const facts = toolFactsOf(block);

  return (
    <span className="tool-title" data-live={props.live || undefined}>
      <span className="tool-verb">{label.verb}</span>
      {label.target !== null &&
        (label.mono ? (
          <code className="tool-target">{label.target}</code>
        ) : (
          <span className="tool-target-plain">{label.target}</span>
        ))}
      {label.counts !== null && <RowCounts added={facts.added} removed={facts.removed} />}
      {props.tag !== null && <span className="tool-tag">{props.tag}</span>}
    </span>
  );
}

/* one quiet row per call */
export function ToolBlock(props: {
  block: ToolBlockData;
  live?: boolean;
  tag?: BackgroundTag | null;
  conversationId?: string;
}): ReactElement {
  const { block } = props;
  const live = (props.live ?? false) && block.is_error === null;
  const stepped = useFindStepsOnto(block.ordinal);
  const [open, toggleOpen] = useToolFindExpansion(stepped);
  const failed = block.is_error === true;
  const subagent = toolFactsOf(block).subagent;
  const image = imagePathOf(block);

  return (
    <div className="tool" data-failed={failed || undefined}>
      <div className="tool-line" data-thumbs={image === null ? undefined : ""}>
        <button type="button" className="tool-head" aria-expanded={open} onClick={toggleOpen}>
          <span className="tool-icon">
            {rowKind(block) === "agent" && subagent !== undefined ? (
              <SubagentMark conversationId={props.conversationId} />
            ) : (
              <ToolKindIcon kind={rowKind(block)} stops={toolFactsOf(block).stops !== undefined} />
            )}
          </span>
          <RowText block={block} live={live} tag={props.tag ?? null} />
          {live && <ToolElapsed rowKey={block.block_id} />}
          {failed && (
            <span className="tool-fail" role="img" aria-label="Failed">
              <CloseIcon size={12} />
            </span>
          )}
          <span className="tool-chevron" aria-hidden="true" />
        </button>
        {image !== null && <StepThumbs paths={[image]} />}
      </div>
      {subagent !== undefined && (
        <SubagentProgress
          facts={subagent}
          blockId={block.block_id}
          runId={block.run_id}
          conversationId={props.conversationId}
        />
      )}
      {live && <ToolLiveTail runId={block.run_id} toolId={block.tool_id} />}
      {open && <ToolDetail block={block} />}
    </div>
  );
}
