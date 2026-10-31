import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApprovalDecision, ApprovalReply } from "../contract/run/approval-contract.ts";
import type { ErrorCode } from "../contract/conversation/reply-contract.ts";
import type { ApiResult } from "../api/markhor-api.ts";
import { approvalCardView } from "./approval-card-state.ts";
import { sendApprovalDecision } from "./approval-decision.ts";

const APPROVAL = "01920000-0000-7000-8000-00000000d001";
const ENVIRONMENT = "01920000-0000-7000-8000-00000000e001";

const allowed: ApiResult<ApprovalReply> = {
  kind: "ok",
  status: 200,
  value: { environment_id: ENVIRONMENT, approval_id: APPROVAL, status: "allowed" },
};

function rejected(status: number, error: ErrorCode): ApiResult<ApprovalReply> {
  return {
    kind: "rejected",
    status,
    error: { environment_id: ENVIRONMENT, error, message: `${error} on purpose` },
    retryAfterMs: null,
  };
}

function scripted(replies: Array<ApiResult<ApprovalReply>>) {
  const bodies: ApprovalDecision[] = [];
  const delays: number[] = [];

  return {
    bodies,
    delays,
    options: {
      api: {
        decideApproval: async (_id: string, body: ApprovalDecision) => {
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

test("an unknown outcome or 5xx replays the same decision until it lands", async () => {
  const lost: ApiResult<ApprovalReply> = { kind: "unknown", reason: "request timed out" };
  const run = scripted([lost, rejected(503, "persistence_failed"), allowed]);

  const outcome = await sendApprovalDecision(run.options, APPROVAL, "allow");

  assert.deepEqual(outcome, { kind: "decided", status: "allowed" });
  assert.deepEqual(run.bodies, [
    { decision: "allow" },
    { decision: "allow" },
    { decision: "allow" },
  ]);
  assert.deepEqual(run.delays, [1_000, 2_000]);
});

test("a 409 is a conflict to refresh, not a failure", async () => {
  const run = scripted([rejected(409, "approval_resolved")]);

  assert.deepEqual(await sendApprovalDecision(run.options, APPROVAL, "deny"), {
    kind: "conflict",
  });
  assert.equal(run.bodies.length, 1);
});

test("a permanent rejection fails without retrying", async () => {
  const run = scripted([rejected(404, "not_found")]);
  const outcome = await sendApprovalDecision(run.options, APPROVAL, "allow");

  assert.equal(outcome.kind, "failed");
  assert.equal(run.bodies.length, 1);
});

test("retries stop after the attempt limit and report the last reason", async () => {
  const lost: ApiResult<ApprovalReply> = { kind: "unknown", reason: "network error" };
  const run = scripted([lost, lost, lost]);
  const outcome = await sendApprovalDecision({ ...run.options, maxAttempts: 3 }, APPROVAL, "allow");

  assert.deepEqual(outcome, { kind: "failed", code: null, message: "network error" });
  assert.equal(run.delays.length, 2);
});

test("the card shows the server's status over its own answer", () => {
  assert.equal(approvalCardView("pending", { kind: "sending", decision: "allow" }).kind, "pending");
  assert.deepEqual(approvalCardView("pending", { kind: "decided", status: "denied" }), {
    kind: "resolved",
    status: "denied",
    label: "Denied",
  });
  assert.deepEqual(approvalCardView("expired", { kind: "decided", status: "allowed" }), {
    kind: "resolved",
    status: "expired",
    label: "Expired (run ended)",
  });
});
