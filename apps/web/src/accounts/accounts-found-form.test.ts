import assert from "node:assert/strict";
import { test } from "node:test";

import { QueryClient } from "@tanstack/react-query";

import type { ApiResult } from "../api/api-result.ts";
import type { AccountReply, AddAccountRequest } from "../contract/agent/account-contract.ts";
import { foundAccountForm, type AddForm } from "./accounts-form.ts";
import { foundRows } from "./accounts-model.ts";
import { accountsKey, submitAccount } from "./accounts-queries.ts";

test("a found folder pre-fills the existing account form without copying a login", () => {
  assert.deepEqual(foundAccountForm({ harness: "codex", folder: "/srv/codex-work" }), {
    harness: "codex",
    label: "codex-work",
    folder: "/srv/codex-work",
  });
});

test("unsupported account harnesses do not offer an invalid add action", () => {
  assert.equal(foundAccountForm({ harness: "opencode", folder: "/srv/open" }), null);
});

const FOUND = [
  { harness: "codex", folder: "/srv/codex-work" },
  { harness: "opencode", folder: "/srv/open" },
] as const;

test("each found folder is a row, and only an addable agent gets an Add form", () => {
  const rows = foundRows(FOUND);

  assert.deepEqual(
    rows.map((row) => row.line),
    ["Found, not added: /srv/codex-work", "Found, not added: /srv/open"],
  );
  assert.deepEqual(rows[0]?.form, {
    harness: "codex",
    folder: "/srv/codex-work",
    label: "codex-work",
  });
  assert.equal(rows[1]?.form, null);
});

function sessionAnswering(result: ApiResult<AccountReply>, seen: AddAccountRequest[]) {
  return {
    environment: { key: "env" },
    api: {
      addAccount: (body: AddAccountRequest) => {
        seen.push(body);

        return Promise.resolve(result);
      },
    },
  };
}

const FORM: AddForm = { harness: "codex", folder: "/srv/codex-work", label: "codex-work" };

test("adding a found folder posts it as an account and refreshes the list", async () => {
  const client = new QueryClient();
  const seen: AddAccountRequest[] = [];
  const reply: AccountReply = {
    environment_id: "env",
    account: {
      account_id: "a1",
      harness: "codex",
      label: "codex-work",
      folder: "/srv/codex-work",
      created_at: "2026-11-09T00:00:00Z",
      sign_in: "unknown",
      signed_in_as: null,
      checked_at: null,
      login_command: "codex login",
      chats: 0,
    },
  };

  client.setQueryData([...accountsKey("env"), "list"], { accounts: [], found: [] });

  const outcome = await submitAccount(
    sessionAnswering({ kind: "ok", status: 201, value: reply }, seen),
    client,
    FORM,
  );

  assert.deepEqual(outcome, { kind: "added", label: "codex-work" });
  assert.deepEqual(seen, [{ harness: "codex", label: "codex-work", folder: "/srv/codex-work" }]);
  assert.equal(client.getQueryState([...accountsKey("env"), "list"])?.isInvalidated, true);
});

test("a refused add reports the server's reason and leaves the list alone", async () => {
  const client = new QueryClient();
  const seen: AddAccountRequest[] = [];
  const outcome = await submitAccount(
    sessionAnswering(
      {
        kind: "rejected",
        status: 400,
        retryAfterMs: null,
        error: { environment_id: null, error: "invalid", message: "That folder is taken." },
      },
      seen,
    ),
    client,
    FORM,
  );

  assert.deepEqual(outcome, { kind: "failed", message: "That folder is taken." });
});

test("a form that fails its own checks is not sent", async () => {
  const seen: AddAccountRequest[] = [];
  const outcome = await submitAccount(
    sessionAnswering({ kind: "unknown", reason: "unused" }, seen),
    new QueryClient(),
    { ...FORM, label: " " },
  );

  assert.equal(outcome.kind, "failed");
  assert.deepEqual(seen, []);
});
