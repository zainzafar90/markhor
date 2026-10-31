import { useCallback, useEffect, useRef, useState } from "react";

import { useAppSession } from "../app/app-context.tsx";
import type { QuestionAnswerBody } from "../contract/run/question-contract.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import type { LocalAnswer } from "./question-card-state.ts";
import { sendQuestionAnswer, type AnswerOutcome } from "./question-answer.ts";

const sleep = (ms: number): Promise<void> => new Promise((resolve) => setTimeout(resolve, ms));

function isStillPending(store: TranscriptStore, blockId: string): boolean {
  const block = store.blocks.get(blockId);

  return block?.kind === "question" && block.status === "pending";
}

export function useQuestionAnswer(
  store: TranscriptStore,
  blockId: string,
  questionId: string,
): { local: LocalAnswer; send(body: QuestionAnswerBody): void } {
  const { api, reportUnauthorized } = useAppSession();
  const [local, setLocal] = useState<LocalAnswer>({ kind: "idle" });
  const mounted = useRef(true);

  useEffect(() => {
    mounted.current = true;
    return () => {
      mounted.current = false;
    };
  }, []);

  const settle = useCallback(
    (outcome: AnswerOutcome, body: QuestionAnswerBody): void => {
      if (outcome.kind === "failed" && outcome.code === "unauthorized") {
        reportUnauthorized();
      }

      /* 409: reload to show the winning answer */
      if (outcome.kind === "conflict" && isStillPending(store, blockId)) {
        void store.load();
      }

      if (!mounted.current) {
        return;
      }

      if (outcome.kind === "answered") {
        setLocal({ kind: "answered", status: outcome.status, answers: body.answers });
      } else if (outcome.kind === "conflict") {
        setLocal({ kind: "checking" });
      } else {
        setLocal({ kind: "failed", message: outcome.message });
      }
    },
    [blockId, reportUnauthorized, store],
  );

  const send = useCallback(
    (body: QuestionAnswerBody): void => {
      setLocal({ kind: "sending", action: body.action });
      void sendQuestionAnswer({ api, sleep }, questionId, body).then((outcome) =>
        settle(outcome, body),
      );
    },
    [api, questionId, settle],
  );

  return { local, send };
}
