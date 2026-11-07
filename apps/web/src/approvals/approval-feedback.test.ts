import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../api/markhor-api.ts";
import type { Block } from "../contract/run/block-contract.ts";
import type { ApprovalReply } from "../contract/run/approval-contract.ts";
import {
  DECLINE_HINT,
  approvalsToDecline,
  declineApprovals,
  declineThenSend,
  pendingApprovalIds,
} from "./approval-feedback.ts";

type Approval = Extract<Block, { kind: "approval" }>;

function approval(id: string, status: Approval["status"]): Approval {
  return {
    block_id: `b-${id}`,
    ordinal: 1,
    run_id: "r1",
    command_id: null,
    kind: "approval",
    approval_id: id,
    tool_name: "Bash",
    summary: "",
    status,
    can_allow_session: false,
  };
}

const ok: ApiResult<ApprovalReply> = {
  kind: "ok",
  status: 200,
  value: { environment_id: "e", approval_id: "a1", status: "denied" },
};

function reply(error: string, status: number): ApiResult<ApprovalReply> {
  return {
    kind: "rejected",
    status,
    error: { environment_id: "e", error: error as never, message: error },
    retryAfterMs: null,
  };
}

function rig(results: Array<ApiResult<ApprovalReply>>) {
  const asked: Array<[string, string]> = [];
  const options = {
    api: {
      decideApproval: async (id: string, body: { decision: string }) => {
        asked.push([id, body.decision]);

        return results[asked.length - 1] ?? assert.fail("too many calls");
      },
    },
    sleep: async () => {},
    maxAttempts: 1,
  };

  return { asked, options };
}

test("the hint names what Send does", () => {
  assert.equal(DECLINE_HINT, "Send to decline with feedback");
});

test("only pending approvals count", () => {
  const blocks = [approval("a1", "pending"), approval("a2", "allowed"), approval("a3", "pending")];

  assert.deepEqual(pendingApprovalIds(blocks), ["a1", "a3"]);
});

test("queueing past a pending approval declines it first; steering leaves that to the server", () => {
  assert.deepEqual(approvalsToDecline({ kind: "queue" }, ["a1", "a2"]), ["a1", "a2"]);
  assert.deepEqual(approvalsToDecline({ kind: "steer", runId: "r1" }, ["a1"]), []);
  assert.deepEqual(approvalsToDecline({ kind: "blocked", reason: "x" }, ["a1"]), []);
  assert.deepEqual(approvalsToDecline({ kind: "queue" }, []), []);
});

test("every pending approval is denied, oldest first, before the message may go", async () => {
  const { asked, options } = rig([ok, ok]);
  const outcome = await declineApprovals(options, ["a1", "a2"]);

  assert.deepEqual(outcome, { kind: "declined" });
  assert.deepEqual(asked, [
    ["a1", "deny"],
    ["a2", "deny"],
  ]);
});

test("an approval someone else already answered is not a failure", async () => {
  const { options } = rig([reply("approval_resolved", 409)]);

  assert.deepEqual(await declineApprovals(options, ["a1"]), { kind: "declined" });
});

test("a failed decline stops the send and says why", async () => {
  const { asked, options } = rig([reply("invalid", 400), ok]);
  const outcome = await declineApprovals(options, ["a1", "a2"]);

  assert.equal(outcome.kind, "failed");
  assert.equal(asked.length, 1);
});

test("repeated decline-and-send while the deny is in flight sends once", async () => {
  const { asked, options } = rig([ok]);
  const gate = { current: false };
  const busy: boolean[] = [];
  let sent = 0;
  const call = () =>
    declineThenSend({
      options,
      gate,
      ids: ["a1"],
      setBusy: (value) => busy.push(value),
      send: () => {
        sent += 1;
      },
      fail: () => assert.fail("no failure"),
    });

  await Promise.all([call(), call(), call()]);
  assert.equal(sent, 1);
  assert.equal(asked.length, 1);
  assert.deepEqual(busy, [true, false]);
  assert.equal(gate.current, false);
});

test("a failed decline releases the gate so a retry can go", async () => {
  const { options } = rig([reply("invalid", 400), ok]);
  const gate = { current: false };
  const messages: string[] = [];
  let sent = 0;
  const call = () =>
    declineThenSend({
      options,
      gate,
      ids: ["a1"],
      setBusy: () => {},
      send: () => {
        sent += 1;
      },
      fail: (message) => messages.push(message),
    });

  await call();
  assert.equal(messages.length, 1);
  await call();
  assert.equal(sent, 1);
});
