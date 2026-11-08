import { useQueryClient } from "@tanstack/react-query";
import { useCallback, useState } from "react";

import type { ApiResult } from "../api/api-result.ts";
import type { AppSession } from "../app/app-session.ts";
import type { ErrorCode } from "../contract/conversation/reply-contract.ts";
import { gitActionStaleKeys } from "../environments/env-invalidation.ts";
import { workspaceErrorCopy, type CopyContext } from "../errors/workspace-error-copy.ts";
import {
  canBranchOff,
  doneLabel,
  runningLabel,
  withAnswer,
  type ConfirmWay,
  type ShipRequest,
} from "./ship-request.ts";

export type ActionState =
  | { kind: "idle" }
  | { kind: "running"; label: string }
  | { kind: "done"; message: string; repoUrl: string | null }
  | { kind: "confirm"; question: string; request: ShipRequest }
  | {
      kind: "failed";
      message: string;
      detail: string | null;
      unknown: boolean;
      code: ErrorCode | null;
    };

type Failed = Exclude<ApiResult<unknown>, { kind: "ok" }>;

function failed(failure: Failed, context: CopyContext): ActionState {
  if (failure.kind === "unknown") {
    return {
      kind: "failed",
      message: `No reply from ${context.envLabel} (${failure.reason}). Trying again is safe; it picks up where it stopped.`,
      detail: null,
      unknown: true,
      code: null,
    };
  }

  const { error } = failure.error;

  if (error === "confirm_required") {
    throw new Error("confirm_required is handled before failed()");
  }

  return {
    kind: "failed",
    message: workspaceErrorCopy(failure, context),
    detail: failure.error.detail ?? null,
    unknown: error === "git_timeout",
    code: error,
  };
}

/* answered merge asked again: checks changed */
function askAgain(question: string, request: ShipRequest): ActionState {
  if (request.action === "merge" && request.body.confirmed) {
    return { kind: "failed", message: question, detail: null, unknown: false, code: null };
  }

  return { kind: "confirm", question, request };
}

async function call(session: AppSession, id: string, request: ShipRequest) {
  if (request.action !== "publish") {
    const result = await session.api.gitAction(id, request);

    return result.kind === "ok"
      ? ({
          kind: "ok",
          facts: {
            done: result.value.done,
            branch: result.value.branch,
            prNumber: result.value.pr_number,
            queued: result.value.queued,
          },
          repoUrl: null,
        } as const)
      : result;
  }

  const result = await session.api.publish(id, request.body);

  return result.kind === "ok"
    ? ({
        kind: "ok",
        facts: {
          done: true,
          branch: result.value.branch,
          prNumber: result.value.pr_number,
          queued: false,
        },
        repoUrl: result.value.published_repo_url,
      } as const)
    : result;
}

/* ship actions converge; retries are always safe */
export function useGitAction(
  session: AppSession,
  conversationId: string,
  context: CopyContext,
  refresh?: () => void,
): {
  state: ActionState;
  run(request: ShipRequest): void;
  answer(way: ConfirmWay): void;
  reset(): void;
} {
  const queryClient = useQueryClient();
  const [state, setState] = useState<ActionState>({ kind: "idle" });
  const { envLabel, baseBranch } = context;

  const run = useCallback(
    (request: ShipRequest) => {
      setState({ kind: "running", label: runningLabel(request) });
      void call(session, conversationId, request).then((result) => {
        if (refresh) {
          refresh();
        } else {
          gitActionStaleKeys(session.environment.key).forEach(
            (queryKey) => void queryClient.invalidateQueries({ queryKey }),
          );
        }

        if (result.kind === "ok") {
          const message = doneLabel(request.action, result.facts);

          setState({ kind: "done", message, repoUrl: result.repoUrl });
          return;
        }

        if (result.kind === "rejected" && result.status === 401) {
          session.reportUnauthorized();
        }

        if (result.kind === "rejected" && result.error.error === "confirm_required") {
          setState(askAgain(result.error.message, request));
          return;
        }

        setState(failed(result, { envLabel, baseBranch }));
      });
    },
    [baseBranch, conversationId, envLabel, queryClient, refresh, session],
  );

  const answer = useCallback(
    (way: ConfirmWay) => {
      if (state.kind === "confirm" && (way === "confirmed" || canBranchOff(state.request))) {
        run(withAnswer(state.request, way));
      }
    },
    [run, state],
  );

  return { state, run, answer, reset: () => setState({ kind: "idle" }) };
}
