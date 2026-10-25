import { lazy, memo, Suspense, useLayoutEffect, useRef, type ReactElement } from "react";

import type { Block } from "../contract/block-contract.ts";
import { isRecoveredText } from "../contract/block-ids.ts";
import { CompactionDivider } from "../context/compaction-divider.tsx";
import { withoutSecrets } from "../errors/error-secrets.ts";
import { CodeRunContext } from "../markdown/code-run.ts";
import { MarkdownText } from "../markdown/markdown-text.tsx";
import { canVeil, veilStream } from "../markdown/stream-veil.ts";
import { countBlockRender, markCommitted } from "../perf/paint-latency.ts";
import { ToolBlock } from "./tool-block.tsx";
import { ToolGroup } from "./tool-group.tsx";
import type { GroupSlot } from "./tool-groups.ts";
import { useActiveRunId, useBlock } from "./transcript-hooks.ts";
import { formatElapsed } from "./transcript-run-clock.ts";
import type { TranscriptStore } from "./transcript-store.ts";
import { UserMessage } from "./user-message.tsx";

const ApprovalCard = lazy(() =>
  import("../approvals/approval-card.tsx").then((module) => ({ default: module.ApprovalCard })),
);
const QuestionCard = lazy(() =>
  import("../questions/question-card.tsx").then((module) => ({ default: module.QuestionCard })),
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
  const body = useRef<HTMLDivElement>(null);

  /* every commit here is a streamed text change */
  useLayoutEffect(() => markCommitted(block_id));

  useLayoutEffect(() => {
    const element = body.current;

    if (!streaming || !element || !canVeil()) {
      return;
    }

    return veilStream(element);
  }, [streaming]);

  return (
    <div className="assistant-text" ref={body}>
      {isRecoveredText(props.block) && <span className="recovered-label">Recovered</span>}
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

  if (status === "completed" && timing !== null && timing.endedAt !== null) {
    return (
      <p className="run-status run-worked">
        Worked for {formatElapsed(timing.endedAt - timing.startedAt)}
      </p>
    );
  }

  if (status === "completed") {
    return <div className="run-status run-completed" aria-hidden="true" />;
  }

  return (
    <p className={`run-status run-${status}`} role={status === "failed" ? "alert" : undefined}>
      {status === "failed" ? "Run failed" : "Run interrupted"}
      {error && <span className="run-error">: {withoutSecrets(error)}</span>}
    </p>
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
      return <RunStatus store={props.store} block={block} />;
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
  }
}

const MemberRow = memo(function MemberRow(props: {
  store: TranscriptStore;
  blockId: string;
}): ReactElement | null {
  const block = useBlock(props.store, props.blockId);

  return block ? <BlockBody store={props.store} block={block} /> : null;
});

export const BlockRow = memo(function BlockRow(props: {
  store: TranscriptStore;
  blockId: string;
  /* null: not part of a folded tool group */
  slot: GroupSlot | null;
}): ReactElement | null {
  const { store, blockId, slot } = props;
  const block = useBlock(store, blockId);

  countBlockRender();

  if (slot?.kind === "member") {
    return null;
  }

  if (slot?.kind === "head") {
    return (
      <ToolGroup
        store={store}
        headId={blockId}
        slot={slot}
        renderMember={(id) => <MemberRow store={store} blockId={id} />}
      />
    );
  }

  return block ? <BlockBody store={store} block={block} /> : null;
});
