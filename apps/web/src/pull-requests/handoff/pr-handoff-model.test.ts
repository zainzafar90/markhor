import assert from "node:assert/strict";
import { test } from "node:test";

import type { PrChecks } from "../../contract/git/pull-request-checks-contract.ts";
import type { PrConversation } from "../../contract/git/pull-request-conversation-contract.ts";
import type { PrDetail } from "../../contract/git/pull-request-detail-contract.ts";
import { check, comment, header, HEAD, thread } from "./pr-handoff-fixture.ts";
import { handoffOffers, signedOutNote } from "./pr-handoff-model.ts";

const CUT = { shown: 0, total: 0 };

function conversation(threads: PrConversation["threads"]): PrConversation {
  return {
    body_reactions: [],
    comments: [],
    comments_cut: CUT,
    reviews: [],
    reviews_cut: CUT,
    threads,
    threads_cut: { shown: threads.length, total: threads.length },
  };
}

function checks(list: PrChecks["checks"]): PrChecks {
  return {
    head_sha: HEAD,
    summary: "failing",
    checks: list,
    cut: { shown: list.length, total: list.length },
  };
}

function detail(over: Partial<PrDetail> = {}): PrDetail {
  return {
    environment_id: "e",
    header: header(),
    checks: { state: "ready", data: checks([check("test", { state: "passing" })]) },
    conversation: { state: "ready", data: conversation([]) },
    files: { state: "ready", data: { head_sha: HEAD, files: [], cut: CUT } },
    ...over,
  };
}

function kinds(of: PrDetail): string[] {
  return handoffOffers(of).map((offer) => offer.kind);
}

test("nothing is offered when checks pass, threads are resolved and there is no conflict", () => {
  assert.deepEqual(kinds(detail()), []);
});

test("a failing check offers fix checks and counts the failures", () => {
  const of = detail({ checks: { state: "ready", data: checks([check("a"), check("b")]) } });

  assert.deepEqual(kinds(of), ["fix-checks"]);
  assert.match(handoffOffers(of)[0]?.label ?? "", /\(2\)/);
});

test("an unresolved thread offers address review even without changes requested", () => {
  const open = thread("t", [comment("fix")]);
  const of = detail({ conversation: { state: "ready", data: conversation([open]) } });

  assert.equal(of.header.review, null);
  assert.deepEqual(kinds(of), ["address-review"]);
});

test("a resolved thread alone offers nothing", () => {
  const done = thread("t", [comment("fine")], { resolved: true });

  assert.deepEqual(
    kinds(detail({ conversation: { state: "ready", data: conversation([done]) } })),
    [],
  );
});

test("a conflict offers resolve conflicts, and unknown mergeable does not", () => {
  assert.deepEqual(kinds(detail({ header: header({ mergeable: "conflicting" }) })), [
    "resolve-conflicts",
  ]);
  assert.deepEqual(kinds(detail({ header: header({ mergeable: "unknown" }) })), []);
});

test("a merged or closed PR offers nothing to fix", () => {
  const of = detail({ header: header({ mergeable: "conflicting", state: "merged" }) });

  assert.deepEqual(kinds(of), []);
});

test("a section that failed to load offers nothing instead of a guess", () => {
  const failed = { class: "gh_unreachable", reset_at: null } as const;

  assert.deepEqual(
    kinds(
      detail({
        checks: { state: "failed", data: failed },
        conversation: { state: "failed", data: failed },
      }),
    ),
    [],
  );
});

test("a signed-out gh is named by machine before anything is sent", () => {
  const out = { class: "gh_logged_out", reset_at: null } as const;
  const note = signedOutNote(detail({ checks: { state: "failed", data: out } }), "the VPS");

  assert.match(note ?? "", /gh is not signed in on the VPS/);
  assert.equal(signedOutNote(detail(), "the VPS"), null);
});
