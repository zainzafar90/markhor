import { memo, useState } from "react";
import { AssetPreview } from "./asset-preview";
import type { TranscriptBlock as Block } from "./transcript-contract";

export const TranscriptBlock = memo(function TranscriptBlock({
  block,
  fixture,
}: {
  block: Block;
  fixture: string;
}) {
  const [expanded, setExpanded] = useState(false);
  if (block.seq % 2 === 0) {
    return (
      <div className="turn-heading">
        <span className="avatar">{block.message_id % 4 === 0 ? "Z" : "✳"}</span>
        <strong>{block.message_id % 4 === 0 ? "You" : "Assistant"}</strong>
        <span>Turn {(block.message_id + 1).toLocaleString()}</span>
      </div>
    );
  }
  if (block.asset) {
    return (
      <article className="message asset-message">
        <p>{block.text}</p>
        {block.asset === "output" ? (
          <a href="/fixture/full?fixture=F3&asset=output">Download full tool output · 50 MB</a>
        ) : (
          <button aria-expanded={expanded} onClick={() => setExpanded(!expanded)}>
            {expanded ? "Close" : "Open"} {block.asset} preview
          </button>
        )}
        {expanded && (
          <AssetPreview fixture={fixture} asset={block.asset} count={block.line_count ?? 0} />
        )}
      </article>
    );
  }
  const isCode = block.kind === "code" || block.kind === "diff";
  return (
    <article className={`message kind-${block.kind}`}>
      {block.kind !== "text" && <span className="block-label">{block.kind}</span>}
      {isCode ? <pre>{block.text}</pre> : <p>{block.text}</p>}
    </article>
  );
});
