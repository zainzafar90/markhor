import type {
  QuestionAnswerBody,
  QuestionReply,
  ResolvedQuestionStatus,
} from "../contract/run/question-contract.ts";
import type { ErrorCode } from "../contract/conversation/reply-contract.ts";
import { backoffDelayMs } from "../api/retry-backoff.ts";
import type { MarkhorApi } from "../api/markhor-api.ts";
import type { ApiResult } from "../api/api-result.ts";

export type AnswerOutcome =
  | { kind: "answered"; status: ResolvedQuestionStatus }
  | { kind: "conflict" }
  | { kind: "failed"; code: ErrorCode | null; message: string };

type AnswerStep = AnswerOutcome | { kind: "retry"; reason: string; delayMs: number };

type AnswerOptions = {
  api: Pick<MarkhorApi, "answerQuestion">;
  sleep(ms: number): Promise<void>;
  maxAttempts?: number;
};

const MAX_ATTEMPTS = 5;

/* replaying the same body is safe: 200 */
function answerQuestionReply(result: ApiResult<QuestionReply>, attempt: number): AnswerStep {
  if (result.kind === "ok") {
    return { kind: "answered", status: result.value.status };
  }

  if (result.kind === "unknown") {
    return { kind: "retry", reason: result.reason, delayMs: backoffDelayMs(attempt) };
  }

  const { error, message } = result.error;

  if (error === "question_answered") {
    return { kind: "conflict" };
  }

  if (error === "rate_limited") {
    return {
      kind: "retry",
      reason: message,
      delayMs: result.retryAfterMs ?? backoffDelayMs(attempt),
    };
  }

  if (result.status >= 500) {
    return { kind: "retry", reason: message, delayMs: backoffDelayMs(attempt) };
  }

  return { kind: "failed", code: error, message };
}

export async function sendQuestionAnswer(
  options: AnswerOptions,
  questionId: string,
  body: QuestionAnswerBody,
): Promise<AnswerOutcome> {
  const maxAttempts = options.maxAttempts ?? MAX_ATTEMPTS;
  let reason = "no attempt made";

  for (let attempt = 0; attempt < maxAttempts; attempt += 1) {
    const result = await options.api.answerQuestion(questionId, body);
    const step = answerQuestionReply(result, attempt);

    if (step.kind !== "retry") {
      return step;
    }

    reason = step.reason;
    console.warn("markhor: question answer retry", { questionId, attempt, reason });

    if (attempt + 1 < maxAttempts) {
      await options.sleep(step.delayMs);
    }
  }

  return { kind: "failed", code: null, message: reason };
}
