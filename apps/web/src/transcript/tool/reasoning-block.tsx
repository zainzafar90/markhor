import { useMemo, useSyncExternalStore, type ReactElement } from "react";

import { BrainIcon } from "../../art/kind-icons.tsx";
import type { Block } from "../../contract/run/block-contract.ts";
import { useFindStepsOnto } from "../../find/find-context.ts";
import { CodeRunContext } from "../../markdown/code/code-run.ts";
import { MarkdownText } from "../../markdown/blocks/markdown-text.tsx";
import type { TranscriptStore } from "../store/transcript-store.ts";
import { useActiveRunId } from "../view/transcript-hooks.ts";
import { reasoningPreview } from "./reasoning-preview.ts";
import { useToolFindExpansion } from "./use-tool-find-expansion.ts";

type ReasoningData = Extract<Block, { kind: "reasoning" }>;

/* thinking while newest in the active run */
function useThinking(store: TranscriptStore, block: ReasoningData): boolean {
  const active = useActiveRunId(store);
  const newest = useSyncExternalStore(
    store.blocks.subscribeOrder,
    () => store.blocks.order().at(-1) === block.block_id,
  );

  return newest && block.run_id !== null && block.run_id === active;
}

/* a thought shaped like a tool row */
export function ReasoningBlock(props: {
  store: TranscriptStore;
  block: ReasoningData;
}): ReactElement {
  const { store, block } = props;
  const thinking = useThinking(store, block);
  const stepped = useFindStepsOnto(block.ordinal);
  const [open, toggleOpen] = useToolFindExpansion(stepped);
  const preview = useMemo(() => reasoningPreview(block.text), [block.text]);

  return (
    <div className="tool reasoning">
      <button type="button" className="tool-head" aria-expanded={open} onClick={toggleOpen}>
        <span className="tool-icon">
          <BrainIcon size={16} />
        </span>
        <span className="tool-title" data-live={thinking || undefined}>
          <span className="tool-verb">{thinking ? "Thinking" : "Thought"}</span>
          {preview !== "" && <span className="tool-target-plain reasoning-preview">{preview}</span>}
        </span>
        <span className="tool-chevron" aria-hidden="true" />
      </button>
      {open && (
        <div className="tool-body reasoning-body" data-find-text="">
          <CodeRunContext value={null}>
            <MarkdownText slot={block.block_id} text={block.text} streaming={thinking} />
          </CodeRunContext>
        </div>
      )}
    </div>
  );
}
