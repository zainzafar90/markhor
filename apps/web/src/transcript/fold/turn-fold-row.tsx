import { Suspense, type ReactElement } from "react";

import { TurnChanges } from "../../git/turn-changes-row.tsx";
import { RunEndMark } from "../activity/run-end-mark.tsx";
import { ReadAloudButton } from "../store/block-row-lazy.ts";
import type { TranscriptStore } from "../store/transcript-store.ts";
import { formatElapsed, runTiming } from "../run/transcript-run-clock.ts";
import { StepListIcon } from "../step/step-icon.tsx";
import { StepRow } from "../step/step-row.tsx";
import { StepThumbs } from "../step-image/step-thumbs.tsx";
import { useFoldImages } from "../step-image/use-step-images.ts";
import type { TurnFold } from "./turn-fold.ts";

/* Worked alone when no clock */
function workedText(timing: { startedAt: number; endedAt: number | null } | null): string {
  if (timing === null || timing.endedAt === null) {
    return "Worked";
  }

  return `Worked for ${formatElapsed(timing.endedAt - timing.startedAt)}`;
}

export function TurnFoldRow(props: {
  store: TranscriptStore;
  fold: TurnFold;
  open: boolean;
  onToggle(runId: string): void;
}): ReactElement {
  const { fold } = props;
  const status = props.store.blocks.get(fold.statusId);
  const worked = workedText(
    runTiming(props.store.runClock, fold.runId, status?.kind === "run_status" ? status : undefined),
  );

  const images = useFoldImages(props.store, fold.ids);

  return (
    <div className="step-line" data-thumbs={images.length === 0 ? undefined : ""}>
      <StepRow
        icon={<StepListIcon />}
        open={props.open}
        onToggle={() => props.onToggle(fold.runId)}
        trailing={<RunEndMark store={props.store} runId={fold.runId} />}
      >
        {worked}
      </StepRow>
      {!props.open && <StepThumbs images={images} />}
    </div>
  );
}

export function TurnEnd(props: { store: TranscriptStore; runId: string | null }): ReactElement {
  const { store, runId } = props;

  return (
    <>
      {runId !== null && (
        <p className="run-status run-worked">
          <Suspense fallback={null}>
            <ReadAloudButton store={store} runId={runId} />
          </Suspense>
        </p>
      )}
      <TurnChanges conversationId={store.conversationId} runId={runId} />
    </>
  );
}
