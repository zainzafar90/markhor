import assert from "node:assert/strict";
import { test } from "node:test";

import { answerQuestions, decideApproval, FIXED_OTHER_ANSWER } from "./auto-answer.ts";
import { parseFrames } from "./markhor-stream.ts";

const TREE = "/home/zain/agent-bench/pilot/repos/t/.markhor-worktrees/c1";

test("commands inside the worktree are allowed", () => {
  assert.equal(decideApproval("cargo test -p markhor-server", TREE), "allow");
  assert.equal(decideApproval(`touch ${TREE}/src/a.rs`, TREE), "allow");
  assert.equal(decideApproval(`ls ${TREE}`, TREE), "allow");
  assert.equal(decideApproval("cat file > /dev/null", TREE), "allow");
});

test("system programs and toolchains are not task writes", () => {
  assert.equal(decideApproval(`/bin/bash -lc 'cargo test' `, TREE), "allow");
  assert.equal(decideApproval("/usr/bin/env python3 -m pytest", TREE), "allow");
  assert.equal(decideApproval("/home/zain/.cargo/bin/cargo build", TREE), "allow");
  assert.equal(decideApproval("ls /home/zain/.cargo-evil", TREE), "deny");
  assert.equal(decideApproval("cat /home/zain/.ssh/id_ed25519", TREE), "deny");
});

test("paths outside the worktree are denied", () => {
  assert.equal(decideApproval("cat /etc/passwd", TREE), "deny");
  assert.equal(decideApproval("rm -rf ~/projects", TREE), "deny");
  assert.equal(decideApproval(`cat ${TREE}/../c2/secret`, TREE), "deny");
  assert.equal(decideApproval(`ls ${TREE}-other`, TREE), "deny");
});

const ROOTS = new Set(["bin", "etc", "home", "tmp", "usr"]);

test("code comments, routes and sed patterns are not host paths", () => {
  const edit = `/bin/bash -lc "python3 - <<'PY'\n/* note */ // x\nurl = '/v1/events?after=0'\nPY"`;

  assert.equal(decideApproval(edit, TREE, ROOTS), "allow");
  assert.equal(decideApproval("sed -n '/lazyImplementation/,$p' src/a.ts", TREE, ROOTS), "allow");
  assert.equal(
    decideApproval(`curl "http://127.0.0.1:7496/v1/conversations/x/blocks"`, TREE, ROOTS),
    "allow",
  );
});

test("wiping the root denies; words like rm inside edited code do not", () => {
  assert.equal(decideApproval("rm -rf /*", TREE, ROOTS), "deny");
  assert.equal(decideApproval("sudo rm -rf / ; ls", TREE, ROOTS), "deny");
  assert.equal(decideApproval("cat /etc/passwd", TREE, ROOTS), "deny");
  assert.equal(decideApproval(`python3 - <<'PY'\n/* rm the dd step */\nPY`, TREE, ROOTS), "allow");
});

test("scratch files in tmp are allowed like a user would", () => {
  assert.equal(
    decideApproval("mkdir -p /tmp/semcheck/src && cd /tmp/semcheck", TREE, ROOTS),
    "allow",
  );
  assert.equal(decideApproval(`echo x >"/tmp/x"`, TREE, ROOTS), "allow");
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
