import { lazy, memo, Suspense, useLayoutEffect, useRef, type ReactElement } from "react";

import type { Block } from "../../contract/run/block-contract.ts";
import { isRecoveredText } from "../../contract/run/block-ids.ts";
import { LimitEnd } from "../../accounts/limit-end.tsx";
import { CompactionDivider } from "../../context/compaction-divider.tsx";
import { withoutSecrets } from "../../errors/error-secrets.ts";
import { TurnChanges } from "../../git/turn-changes-row.tsx";
import { CodeRunContext } from "../../markdown/code/code-run.ts";
import { MarkdownText } from "../../markdown/blocks/markdown-text.tsx";
import { canVeil, veilStream } from "../../markdown/streaming/stream-veil.ts";
import { countBlockRender, markCommitted } from "../../perf/paint-latency.ts";
import { HandoffDivider } from "../../handoff/handoff-divider.tsx";
import { ForkSeam } from "../../rewind/fork-seam.tsx";
import { ScheduleResumeButton } from "../../schedule/schedule-resume-button.tsx";
import { useReducedMotion } from "../../ui/use-reduced-motion.ts";
import { runEndLabel } from "../run/run-end-label.ts";
import { NoticeRow } from "../run/notice-row.ts";
import { ToolBlock } from "../tool/tool-block.tsx";
import { useActiveRunId, useBlock } from "../view/transcript-hooks.ts";
import { formatElapsed } from "../run/transcript-run-clock.ts";
import type { TranscriptStore } from "./transcript-store.ts";
import { UserMessage } from "../message/user-message.tsx";

const ApprovalCard = lazy(() =>
  import("../../approvals/approval-card.tsx").then((module) => ({ default: module.ApprovalCard })),
);
const QuestionCard = lazy(() =>
  import("../../questions/question-card.tsx").then((module) => ({ default: module.QuestionCard })),
);
const ReadAloudButton = lazy(() =>
  import("../../voice/voice-read-aloud-button.tsx").then((module) => ({
    default: module.ReadAloudButton,
  })),
);

function useStreaming(store: TranscriptStore, runId: string | null): boolean {
  const active = useActiveRunId(store);

  return runId !== null && active === runId;
}

function AssistantText(props: {
  store: TranscriptStore;
  block: Extract<Block, { kind: "assistant_text" }>;
}): ReactElement {
  const { block_id, text, run_id } = props.block;
  const streaming = useStreaming(props.store, run_id);
  const reduced = useReducedMotion();
  const body = useRef<HTMLDivElement>(null);

  /* every commit here is a streamed text change */
  useLayoutEffect(() => markCommitted(block_id));

  useLayoutEffect(() => {
    const element = body.current;

    if (!streaming || reduced || !element || !canVeil()) {
      return;
    }

    return veilStream(element);
  }, [streaming, reduced]);

  return (
    <div className="assistant-text" ref={body} data-find-text="" data-block-id={block_id}>
      {isRecoveredText(props.block) && (
        <span className="recovered-label" data-find-skip="">
          Recovered
        </span>
      )}
      <MarkdownText slot={block_id} text={text} streaming={streaming} />
    </div>
  );
}

function Reasoning(props: {
  store: TranscriptStore;
  block: Extract<Block, { kind: "reasoning" }>;
}): ReactElement {
  const { block_id, text, run_id } = props.block;
  const streaming = useStreaming(props.store, run_id);

  return (
    <details className="reasoning">
      <summary>
        <span className="reasoning-label">Thinking</span>
        <span className="reasoning-preview">{text.split("\n")[0]}</span>
      </summary>
      <div className="reasoning-body">
        <CodeRunContext value={null}>
          <MarkdownText slot={block_id} text={text} streaming={streaming} />
        </CodeRunContext>
      </div>
    </details>
  );
}

function RunStatus(props: {
  store: TranscriptStore;
  block: Extract<Block, { kind: "run_status" }>;
}): ReactElement {
  const { status, error, run_id } = props.block;
  const timing = run_id === null ? null : props.store.runClock.timing(run_id);

  if (status === "completed") {
    return (
      <p className="run-status run-worked">
        {timing !== null && timing.endedAt !== null && (
          <>Worked for {formatElapsed(timing.endedAt - timing.startedAt)}</>
        )}
        {run_id !== null && (
          <Suspense fallback={null}>
            <ReadAloudButton store={props.store} runId={run_id} />
          </Suspense>
        )}
      </p>
    );
  }

  return (
    <>
      <p className={`run-status run-${status}`} role={status === "failed" ? "alert" : undefined}>
        {runEndLabel(props.block)}
        {error && <span className="run-error">: {withoutSecrets(error)}</span>}
      </p>
      {props.block.reason === "usage_limit" && run_id !== null && (
        <ScheduleResumeButton conversationId={props.store.conversationId} runId={run_id} />
      )}
      <LimitEnd store={props.store} block={props.block} />
    </>
  );
}

function BlockBody(props: { store: TranscriptStore; block: Block }): ReactElement {
  const { block } = props;

  switch (block.kind) {
    case "user_text": {
      return <UserMessage store={props.store} block={block} />;
    }
    case "assistant_text": {
      return <AssistantText store={props.store} block={block} />;
    }
    case "reasoning": {
      return <Reasoning store={props.store} block={block} />;
    }
    case "tool": {
      return <ToolBlock block={block} />;
    }
    case "run_status": {
      return (
        <>
          <RunStatus store={props.store} block={block} />
          <TurnChanges conversationId={props.store.conversationId} runId={block.run_id} />
        </>
      );
    }
    case "approval": {
      return (
        <Suspense fallback={null}>
          <ApprovalCard store={props.store} block={block} />
        </Suspense>
      );
    }
    case "question": {
      return (
        <Suspense fallback={null}>
          <QuestionCard store={props.store} block={block} />
        </Suspense>
      );
    }
    case "compaction": {
      return <CompactionDivider counts={block} />;
    }
    case "notice": {
      return <NoticeRow block={block} />;
    }
    case "fork_seam": {
      return <ForkSeam block={block} />;
    }
    case "agent_switch": {
      return <HandoffDivider block={block} />;
    }
  }
}

export const BlockRow = memo(function BlockRow(props: {
  store: TranscriptStore;
  blockId: string;
}): ReactElement | null {
  const block = useBlock(props.store, props.blockId);

  countBlockRender();

  return block ? <BlockBody store={props.store} block={block} /> : null;
});
