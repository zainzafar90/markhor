import type { ChatGroupReply } from "../contract/conversation/chat-group-contract.ts";
import { workspaceErrorCopy } from "../errors/workspace-error-copy.ts";
import { allStarted } from "./chat-group-progress.ts";
import { isUnknownOutcome } from "../api/idempotent-retry.ts";
import type { GroupSendOutcome } from "./chat-group-send.ts";

export type ChatGroupSendState =
  | { kind: "idle" }
  | { kind: "sending" }
  | { kind: "partial"; reply: ChatGroupReply }
  | { kind: "done"; reply: ChatGroupReply }
  | { kind: "failed"; message: string; retryable: boolean };

export type SendSettled = {
  state: ChatGroupSendState;
  keepRequest: boolean;
};

export function nextSendState(outcome: GroupSendOutcome, envLabel: string): SendSettled {
  switch (outcome.kind) {
    case "sent": {
      const done = allStarted(outcome.reply.group);

      return {
        state: done
          ? { kind: "done", reply: outcome.reply }
          : { kind: "partial", reply: outcome.reply },
        keepRequest: !done,
      };
    }
    case "unauthorized": {
      return {
        state: {
          kind: "failed",
          message: "This browser is not signed in to the server.",
          retryable: true,
        },
        keepRequest: true,
      };
    }
    case "failed": {
      const retryable = isUnknownOutcome(outcome.failure);

      return {
        state: {
          kind: "failed",
          message: workspaceErrorCopy(outcome.failure, { envLabel }),
          retryable,
        },
        keepRequest: retryable,
      };
    }
  }
}
