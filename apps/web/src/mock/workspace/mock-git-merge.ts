import type { ApiResult } from "../../api/markhor-api.ts";
import type { GitMergeOptions, MergeMethod } from "../../contract/git/git-action-contract.ts";
import type { MockJournal } from "../mock-journal.ts";
import { ok, rejection } from "../mock-reply.ts";
import { gitTarget } from "./mock-git.ts";

/* the mock repo forbids merge commits, like many squash-only repos */
const ALLOWED: MergeMethod[] = ["squash", "rebase"];

const lastUsed = new WeakMap<MockJournal, MergeMethod>();

function defaultMethod(journal: MockJournal): MergeMethod {
  const last = lastUsed.get(journal);

  return last !== undefined && ALLOWED.includes(last) ? last : "squash";
}

export function mockMergeOptions(
  journal: MockJournal,
  conversationId: string,
): ApiResult<GitMergeOptions> {
  const target = gitTarget(journal, conversationId);

  if ("kind" in target) {
    return target;
  }

  return ok(200, { allowed: ALLOWED, default: defaultMethod(journal) });
}

export function chooseMockMethod(
  journal: MockJournal,
  asked: MergeMethod | null,
): MergeMethod | ApiResult<never> {
  const method = asked ?? defaultMethod(journal);

  if (!ALLOWED.includes(method)) {
    return rejection(journal, "invalid", `this repo no longer allows ${method} merges`);
  }

  return method;
}

export function rememberMockMethod(journal: MockJournal, method: MergeMethod): void {
  lastUsed.set(journal, method);
}
