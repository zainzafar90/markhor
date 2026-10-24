import assert from "node:assert/strict";
import { test } from "node:test";

import { answerQuestions, decideApproval, FIXED_OTHER_ANSWER } from "./auto-answer.ts";
import { parseFrames } from "./zenro-stream.ts";

const TREE = "/home/zain/agent-bench/pilot/repos/t/.zenro-worktrees/c1";

test("commands inside the worktree are allowed", () => {
  assert.equal(decideApproval("cargo test -p zenro-server", TREE), "allow");
  assert.equal(decideApproval(`touch ${TREE}/src/a.rs`, TREE), "allow");
  assert.equal(decideApproval(`ls ${TREE}`, TREE), "allow");
  assert.equal(decideApproval("cat file > /dev/null", TREE), "allow");
});

test("paths outside the worktree are denied", () => {
  assert.equal(decideApproval("cat /etc/passwd", TREE), "deny");
  assert.equal(decideApproval("rm -rf ~/projects", TREE), "deny");
  assert.equal(decideApproval(`cat ${TREE}/../c2/secret`, TREE), "deny");
  assert.equal(decideApproval(`ls ${TREE}-other`, TREE), "deny");
  assert.equal(decideApproval(`echo x >"/tmp/x"`, TREE), "deny");
});

test("questions take the first option, else a fixed answer", () => {
  const reply = answerQuestions([
    { id: "q1", options: [{ label: "Vitest" }, { label: "Node test" }], allow_other: true },
    { id: "q2", options: [], allow_other: true },
  ]);

  assert.deepEqual(reply, {
    action: "answer",
    answers: [
      { question_id: "q1", labels: ["Vitest"], other: null },
      { question_id: "q2", labels: [], other: FIXED_OTHER_ANSWER },
    ],
  });
});

test("an unanswerable question is skipped", () => {
  assert.deepEqual(answerQuestions([{ id: "q1", options: [], allow_other: false }]), {
    action: "skip",
    answers: [],
  });
  assert.equal(answerQuestions("nonsense").action, "skip");
});

test("SSE frames split on blank lines and keep the rest", () => {
  const { frames, rest } = parseFrames(
    'id: 1\ndata: {"a":1}\n\n: heartbeat\n\nevent: resync_required\ndata: x\n\ndata: part',
  );

  assert.deepEqual(frames, [
    { event: null, data: ['{"a":1}'] },
    { event: null, data: [] },
    { event: "resync_required", data: ["x"] },
  ]);
  assert.equal(rest, "data: part");
});
