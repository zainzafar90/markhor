import assert from "node:assert/strict";
import { test } from "node:test";

import type { QuestionAnswerBody, QuestionReply } from "../contract/run/question-contract.ts";
import type { ErrorCode } from "../contract/conversation/reply-contract.ts";
import type { ApiResult } from "../api/markhor-api.ts";
import { sendQuestionAnswer } from "./question-answer.ts";

const QUESTION = "01920000-0000-7000-8000-00000000f001";
const ENVIRONMENT = "01920000-0000-7000-8000-00000000e001";

const BODY: QuestionAnswerBody = {
  action: "answer",
  answers: [{ question_id: "q1", labels: ["Node test"], other: null }],
};

const answered: ApiResult<QuestionReply> = {
  kind: "ok",
  status: 200,
  value: { environment_id: ENVIRONMENT, question_id: QUESTION, status: "answered" },
};

function rejected(status: number, error: ErrorCode): ApiResult<QuestionReply> {
  return {
    kind: "rejected",
    status,
    error: { environment_id: ENVIRONMENT, error, message: `${error} on purpose` },
    retryAfterMs: null,
  };
}

function scripted(replies: Array<ApiResult<QuestionReply>>) {
  const bodies: QuestionAnswerBody[] = [];
  const delays: number[] = [];

  return {
    bodies,
    delays,
    options: {
      api: {
        answerQuestion: async (_id: string, body: QuestionAnswerBody) => {
          bodies.push(body);
          return replies[bodies.length - 1] ?? assert.fail("too many attempts");
        },
      },
      sleep: async (ms: number) => {
        delays.push(ms);
      },
    },
  };
}

test("an unknown outcome or 5xx replays the same body until it lands", async () => {
  const lost: ApiResult<QuestionReply> = { kind: "unknown", reason: "request timed out" };
  const run = scripted([lost, rejected(503, "persistence_failed"), answered]);

  const outcome = await sendQuestionAnswer(run.options, QUESTION, BODY);

  assert.deepEqual(outcome, { kind: "answered", status: "answered" });
  assert.deepEqual(run.bodies, [BODY, BODY, BODY]);
  assert.deepEqual(run.delays, [1_000, 2_000]);
});

test("a 409 question_answered is a conflict to refresh, not a failure", async () => {
  const run = scripted([rejected(409, "question_answered")]);

  assert.deepEqual(await sendQuestionAnswer(run.options, QUESTION, BODY), { kind: "conflict" });
  assert.equal(run.bodies.length, 1);
});

test("a permanent rejection fails without retrying", async () => {
  const run = scripted([rejected(400, "invalid")]);
  const outcome = await sendQuestionAnswer(run.options, QUESTION, BODY);

  assert.deepEqual(outcome, { kind: "failed", code: "invalid", message: "invalid on purpose" });
  assert.equal(run.bodies.length, 1);
});

test("retries stop after the attempt limit and report the last reason", async () => {
  const lost: ApiResult<QuestionReply> = { kind: "unknown", reason: "network error" };
  const run = scripted([lost, lost]);
  const outcome = await sendQuestionAnswer({ ...run.options, maxAttempts: 2 }, QUESTION, BODY);

  assert.deepEqual(outcome, { kind: "failed", code: null, message: "network error" });
  assert.equal(run.delays.length, 1);
});
