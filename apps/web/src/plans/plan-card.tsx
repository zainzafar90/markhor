import { useState, type ReactElement } from "react";

import type { Block } from "../contract/run/block-contract.ts";
import { MarkdownText } from "../markdown/blocks/markdown-text.tsx";
import { RichCopyButton } from "../markdown/code/rich-copy-button.tsx";
import "../styles/agent-card.css";
import "../styles/plan-card.css";
import { ToolBlock } from "../transcript/tool/tool-block.tsx";
import { useActiveRunId } from "../transcript/view/transcript-hooks.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { PlanApprovalActions, PlanImplementNow } from "./plan-actions.tsx";
import { planBody, planPreview, planTitle } from "./plan-card-model.ts";
import { useIsNewestPlan, usePlanApproval } from "./use-plan-links.ts";
import { usePlanSetting } from "./use-plan-setting.ts";
import { usePlanText } from "./use-plan-text.ts";

type ToolBlockData = Extract<Block, { kind: "tool" }>;

function PlanBody(props: { slot: string; markdown: string }): ReactElement {
  const [open, setOpen] = useState(false);
  const preview = planPreview(props.markdown);
  const text = open || !preview.clipped ? props.markdown : preview.text;

  return (
    <div className="plan-body" data-find-text="">
      <MarkdownText slot={props.slot} text={text} streaming={false} />
      {preview.clipped && (
        <button
          type="button"
          className="link-button plan-more"
          aria-expanded={open}
          onClick={() => setOpen(!open)}
        >
          {open ? "Collapse" : "Expand"}
        </button>
      )}
    </div>
  );
}

function planHeading(text: { kind: string; title?: string }, markdown: string | null): string {
  if (markdown === null) {
    return "";
  }

  return text.title ?? planTitle(markdown) ?? "";
}

/* a Claude ExitPlanMode call; owns its approval's actions */
export function PlanCard(props: { store: TranscriptStore; block: ToolBlockData }): ReactElement {
  const { store, block } = props;
  const text = usePlanText(block);
  const approval = usePlanApproval(store, block);
  const newest = useIsNewestPlan(store, block);
  const plan = usePlanSetting(store.conversationId);
  const running = useActiveRunId(store) !== null;

  if (text.kind === "none") {
    return <ToolBlock block={block} />;
  }

  const markdown = text.kind === "ready" ? text.markdown : null;
  const offerImplement = approval === null && newest && !running;

  return (
    <div className="agent-card-block">
      <section className="plan-card agent-card" aria-label="Plan">
        <header className="plan-head agent-card-band">
          <span className="plan-badge">Plan</span>
          <span className="plan-title">{planHeading(text, markdown)}</span>
          {markdown !== null && <RichCopyButton label="Copy" getText={() => markdown} />}
        </header>
        {markdown !== null && <PlanBody slot={block.block_id} markdown={planBody(markdown)} />}
        {text.kind === "ready" && text.cut && <p className="agent-card-note">Plan was cut</p>}
        {text.kind === "loading" && <p className="agent-card-note">Loading plan…</p>}
        {text.kind === "failed" && (
          <p className="agent-card-note approval-error" role="alert">
            {text.message}
          </p>
        )}
        {approval !== null && <PlanApprovalActions store={store} approval={approval} />}
        {offerImplement && markdown !== null && <PlanImplementNow store={store} plan={plan} />}
      </section>
    </div>
  );
}
