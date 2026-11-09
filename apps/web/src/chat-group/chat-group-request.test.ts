import assert from "node:assert/strict";
import { test } from "node:test";

import { parseWith } from "../contract/contract-reader.ts";
import { readCreateChatGroup } from "../contract/conversation/chat-group-request-contract.ts";
import { targetLabels } from "./chat-group-labels.ts";
import { buildGroupRequest, newChatGroupIds, type ChatGroupDraft } from "./chat-group-request.ts";
import { partnerTarget, type ChatGroupTarget } from "./chat-group-target.ts";
import { OFF, planReducer } from "./chat-group-targets.ts";

const OPEN_CHAT = "01920000-0000-7000-8000-00000000c001";

function counter(): () => string {
  let next = 0;

  return () => {
    next += 1;

    return `01920000-0000-7000-8000-${String(next).padStart(12, "0")}`;
  };
}

test("worktree requests carry the picked base; folder requests drop it", () => {
  const ids = newChatGroupIds(OPEN_CHAT, 3, counter());

  assert.equal(buildGroupRequest(ids, { ...DRAFT, base: "main" }).base, "main");
  assert.equal("base" in buildGroupRequest(ids, { ...DRAFT, base: null }), false);
  assert.equal(
    "base" in buildGroupRequest(ids, { ...DRAFT, placement: "in_folder", base: "main" }),
    false,
  );
});

const DRAFT: ChatGroupDraft = {
  text: "Fix the flaky login test.",
  projectId: "01920000-0000-7000-8000-0000000b0001",
  placement: "worktree",
  targets: [
    { harness: "claude", model: "opus", effort: null },
    { harness: "codex", model: null, effort: "high" },
    { harness: "claude", model: "opus", effort: null },
  ],
  attachments: [],
  imagesAsFiles: false,
};

test("the open chat is target 0 and the others get new chat ids", () => {
  const ids = newChatGroupIds(OPEN_CHAT, 3, counter());
  const request = buildGroupRequest(ids, DRAFT);

  assert.equal(request.targets[0]?.conversation_id, OPEN_CHAT);
  assert.notEqual(request.targets[1]?.conversation_id, OPEN_CHAT);
  assert.equal(new Set(request.targets.map((target) => target.conversation_id)).size, 3);
});

test("every target gets its own command id, so no first prompt is shared", () => {
  const request = buildGroupRequest(newChatGroupIds(OPEN_CHAT, 3, counter()), DRAFT);

  assert.equal(new Set(request.targets.map((target) => target.command_id)).size, 3);
});

test("the same ids and draft build the same request, so a retry replays", () => {
  const ids = newChatGroupIds(OPEN_CHAT, 3, counter());

  assert.deepEqual(buildGroupRequest(ids, DRAFT), buildGroupRequest(ids, DRAFT));
});

test("two sends mint different ids, so a second send is a second group", () => {
  const first = newChatGroupIds(OPEN_CHAT, 3);
  const second = newChatGroupIds(OPEN_CHAT, 3);

  assert.notEqual(first.groupId, second.groupId);
});

test("worktrees send no permission mode and a shared folder sends ask on every target", () => {
  const ids = newChatGroupIds(OPEN_CHAT, 3, counter());
  const worktree = buildGroupRequest(ids, DRAFT);
  const folder = buildGroupRequest(ids, { ...DRAFT, placement: "in_folder", projectId: null });

  assert.deepEqual(
    worktree.targets.map((target) => target.permission_mode),
    [null, null, null],
  );
  assert.deepEqual(
    folder.targets.map((target) => target.permission_mode),
    ["ask", "ask", "ask"],
  );
});

test("attachments and the files flag are left out when unused, as the server omits them", () => {
  const request = buildGroupRequest(newChatGroupIds(OPEN_CHAT, 3, counter()), DRAFT);

  assert.equal("attachments" in request, false);
  assert.equal("images_as_files" in request, false);
});

test("staged uploads go as ids, so nothing is uploaded again", () => {
  const upload = "01920000-0000-7000-8000-0000000a7001";
  const request = buildGroupRequest(newChatGroupIds(OPEN_CHAT, 3, counter()), {
    ...DRAFT,
    attachments: [upload],
    imagesAsFiles: true,
  });

  assert.deepEqual(request.attachments, [upload]);
  assert.equal(request.images_as_files, true);
});

test("the built request is one the contract reader accepts", () => {
  const request = buildGroupRequest(newChatGroupIds(OPEN_CHAT, 3, counter()), {
    ...DRAFT,
    attachments: ["01920000-0000-7000-8000-0000000a7001"],
  });
  const wire: unknown = JSON.parse(JSON.stringify(request));

  assert.equal(parseWith(readCreateChatGroup, wire).ok, true);
});

test("with the open chat out of the group every target gets a new chat id", () => {
  const ids = newChatGroupIds(null, 2, counter());
  const request = buildGroupRequest(ids, { ...DRAFT, targets: DRAFT.targets.slice(0, 2) });

  assert.equal(
    request.targets.some((target) => target.conversation_id === OPEN_CHAT),
    false,
  );
  assert.equal(new Set(request.targets.map((target) => target.conversation_id)).size, 2);
});

const ACP: ChatGroupTarget = { harness: "acp", acpAgent: "hermes", model: null, effort: null };
const CODEX: ChatGroupTarget = { harness: "codex", model: null, effort: null };

function acpIds(): ReturnType<typeof newChatGroupIds> {
  let next = 0;

  return newChatGroupIds(null, 2, () => {
    next += 1;

    return `01920000-0000-7000-8000-${String(next).padStart(12, "0")}`;
  });
}

test("an acp target is labelled by its agent, so two agents stay apart", () => {
  const labels = targetLabels([ACP, { ...ACP, acpAgent: "goose" }]);

  assert.deepEqual(labels, ["hermes", "goose"]);
});

test("an acp target carries its agent and a native one carries none", () => {
  const request = buildGroupRequest(acpIds(), {
    text: "Fix it.",
    projectId: null,
    placement: "in_folder",
    targets: [ACP, CODEX],
    attachments: [],
    imagesAsFiles: false,
  });

  assert.equal(request.targets[0]?.acp_agent, "hermes");
  assert.equal("acp_agent" in (request.targets[1] ?? {}), false);
  assert.equal(parseWith(readCreateChatGroup, request).ok, true);
});

test("the partner can be an acp agent and keeps its id", () => {
  const partner = partnerTarget("claude", ["claude", "acp:hermes"]);

  assert.equal(partner?.harness, "acp");
  assert.equal(partner?.acpAgent, "hermes");
});

test("replacing a target's agent drops the old acp agent", () => {
  const plan = planReducer(OFF, { kind: "add", target: ACP });
  const next = planReducer(plan, { kind: "replace", index: 0, target: CODEX });

  assert.deepEqual(next.on ? next.others : [], [CODEX]);
});
