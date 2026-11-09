import type { ApiResult } from "../../api/api-result.ts";
import type { GitMergeOptions, MergeMethod } from "../../contract/git/git-action-contract.ts";
import type {
  ProjectMergeMethod,
  SetProjectMergeMethod,
} from "../../contract/git/worktree-settings-contract.ts";
import type { MockJournal } from "../mock-journal.ts";
import { ok, rejection } from "../mock-reply.ts";
import { gitTarget } from "./mock-git.ts";
import { liveProject } from "./mock-workspace-state.ts";

/* repo forbids merge commits, like squash-only repos */
const ALLOWED: MergeMethod[] = ["squash", "rebase"];

const lastUsed = new WeakMap<MockJournal, MergeMethod>();

function defaultMethod(journal: MockJournal, projectId: string | null): MergeMethod {
  const project = projectId === null ? undefined : journal.workspace.mergeMethods.get(projectId);
  const last = project !== undefined && ALLOWED.includes(project) ? project : lastUsed.get(journal);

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

  return ok(200, {
    allowed: ALLOWED,
    default: defaultMethod(journal, target.conversation.projectId),
  });
}

export function chooseMockMethod(
  journal: MockJournal,
  asked: MergeMethod | null,
  projectId: string | null,
): MergeMethod | ApiResult<never> {
  const method = asked ?? defaultMethod(journal, projectId);

  if (!ALLOWED.includes(method)) {
    return rejection(journal, "invalid", `this repo no longer allows ${method} merges`);
  }

  return method;
}

export function rememberMockMethod(journal: MockJournal, method: MergeMethod): void {
  lastUsed.set(journal, method);
}

export function getMockMergeMethod(
  journal: MockJournal,
  projectId: string,
): ApiResult<ProjectMergeMethod> {
  if (!liveProject(journal.workspace, projectId)) {
    return rejection(journal, "not_found", "project not found");
  }

  return ok(200, {
    environment_id: journal.environmentId,
    project_id: projectId,
    method: journal.workspace.mergeMethods.get(projectId) ?? null,
  });
}

export function setMockMergeMethod(
  journal: MockJournal,
  projectId: string,
  body: SetProjectMergeMethod,
): ApiResult<ProjectMergeMethod> {
  if (body.method === null) {
    journal.workspace.mergeMethods.delete(projectId);
  } else {
    journal.workspace.mergeMethods.set(projectId, body.method);
  }

  return getMockMergeMethod(journal, projectId);
}
