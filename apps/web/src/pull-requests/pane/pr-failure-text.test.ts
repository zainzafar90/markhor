import assert from "node:assert/strict";
import { test } from "node:test";

import type { Failure } from "../../errors/workspace-error-copy.ts";
import { readFailureText, resetText, sectionFailureText } from "./pr-failure-text.ts";

const NOW = Date.parse("2026-10-26T09:00:00Z");
const CONTEXT = { envLabel: "Mac", now: NOW };

test("a logged out section names the machine so the user knows where to sign in", () => {
  const text = sectionFailureText(
    "Review threads",
    { class: "gh_logged_out", reset_at: null },
    CONTEXT,
  );

  assert.equal(text, "Review threads couldn't load: gh is not signed in on Mac.");
});

test("a rate limit shows the reset time the host gave", () => {
  const failure = { class: "gh_rate_limited", reset_at: "2026-10-26T09:15:00Z" } as const;

  assert.match(sectionFailureText("Checks", failure, CONTEXT), /resets in 15 min/);
});

test("a rate limit without a time says so instead of inventing one", () => {
  assert.equal(resetText(null, NOW), "reset time unknown");
  assert.equal(resetText("2026-10-26T08:00:00Z", NOW), "should have reset by now");
});

test("a rate limited read shows the reset time and a logged out read names the machine", () => {
  const limited: Failure = {
    kind: "rejected",
    status: 429,
    retryAfterMs: null,
    error: {
      environment_id: null,
      error: "gh_rate_limited",
      message: "limited",
      reset_at: "2026-10-26T09:15:00Z",
    },
  };
  const out: Failure = {
    kind: "rejected",
    status: 422,
    retryAfterMs: null,
    error: { environment_id: null, error: "gh_logged_out", message: "x" },
  };

  assert.match(readFailureText(limited, CONTEXT), /resets in 15 min/);
  assert.match(readFailureText(out, CONTEXT), /Mac/);
});

test("a timeout says the read took too long, not that it failed for good", () => {
  const text = sectionFailureText("Files", { class: "gh_timeout", reset_at: null }, CONTEXT);

  assert.match(text, /took too long/);
});
